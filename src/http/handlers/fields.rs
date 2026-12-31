use laravel::auth::Authenticated;
use laravel::head::{self, Head};
use laravel::inertia::{self, props};
use laravel::lang;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::str::Ulid;
use laravel::validation::{Field as Input, Message, Rule, RuleError, Rules, ValidationRule, invalid};
use serde::Deserialize;
use serde_json::{Value, json};
use tenancy::prelude::*;

use crate::actions::item_types;
use crate::actions::item_types::fields::{self, Choices, Found, Refused};
use crate::http::handlers::item_types::{ItemTypeParams, gone as type_gone};
use crate::models::{Field, FieldKind, Settings, Space, TextFormat, User};
use crate::rules;
use crate::support::addresses::{FIELD, FIELD_ORDER, FIELD_SHARING, FIELDS, MISSING_SHARED_FIELDS, NEW_FIELD};
use crate::support::locale::Locale;
use crate::support::{field_kinds, journal, numbers};

const MOST_DECIMALS: i16 = 4;
const MOST_DIGITS: usize = 15;
const SHORTEST_ISBN: i32 = 10;

pub async fn index(space: Current<Space>, Params(params): Params<ItemTypeParams>) -> laravel::Result<Response> {
    let Some((item_type, places)) = fields::all(&space, params.r#type).await? else {
        return Ok(type_gone(&space)?.into_response());
    };
    head::merge(Head::new().title(lang::get!("Fields of :name", name = &item_type.plural_name)));

    let page = inertia::render(
        "Spaces/Fields/Index",
        props! {
            itemType => &item_type.plural_name,
            fields => places
                .iter()
                .map(|place| {
                    let mut row = for_list(&place.field);
                    row["required"] = json!(place.required);
                    row["shared"] = json!(place.field.is_shared().then(|| shared_by(place.field.places.count())));
                    row["link"] = json!(FIELD.of_field(&space, item_type.id, place.field_id));
                    row
                })
                .collect::<Vec<Value>>(),
            links => json!({
                "create": NEW_FIELD.in_space_with(&space, item_type.id),
                "addShared": MISSING_SHARED_FIELDS.in_space_with(&space, item_type.id),
                "order": FIELD_ORDER.in_space_with(&space, item_type.id),
            }),
        },
    );

    Ok(page.into_response())
}

/// What a list tells about any field.
pub fn for_list(field: &Field) -> Value {
    json!({
        "id": field.id,
        "name": field.name,
        "address": field.address,
        "kind": field_kinds::describe(field.kind).title,
        "settings": journal::details(&fields::details(field)),
    })
}

fn shared_by(types: u64) -> String {
    lang::choice!(types, "Shared: :count item type", "Shared: :count item types")
}

pub async fn create(space: Current<Space>, Params(params): Params<ItemTypeParams>) -> laravel::Result<Response> {
    let Some(item_type) = item_types::find(&space, params.r#type).await? else {
        return Ok(type_gone(&space)?.into_response());
    };
    head::merge(Head::new().title(lang::get!("Add a field")));

    let page = inertia::render(
        "Spaces/Fields/Create",
        props! {
            itemType => &item_type.plural_name,
            kinds => field_kinds::all(),
            list => FIELDS.in_space_with(&space, item_type.id),
        },
    );

    Ok(page.into_response())
}

#[derive(Deserialize)]
pub struct FieldParams {
    pub r#type: Ulid,
    pub field: Ulid,
}

/// The name and the address are required, but they are `Option`s: without one of them, a `String` would hide the errors of
/// the kind and its settings.
#[laravel::input]
#[validate(authenticated, rules = Self::rules)]
pub struct FieldForm {
    #[validate(bail, required.message("Fill in this field."), max_length(100).message("This text is too long."), rules::OneLine)]
    name: Option<String>,
    #[transform(lowercase)]
    #[validate(bail, required.message("Fill in this field."), rules::FieldAddress)]
    address: Option<String>,
    /// Only for a new field: nothing reads it afterwards.
    #[validate(invalid = "Choose a kind.")]
    pub kind: Option<FieldKind>,
    #[validate(max_length(500).message("This text is too long."), rules::Lines)]
    help: Option<String>,
    /// Only for the field of a type.
    #[serde(default)]
    required: bool,
    max_length: Option<String>,
    #[validate(invalid = "Choose a format.")]
    format: Option<TextFormat>,
    #[validate(invalid = "Choose from 0 to 4 decimals.")]
    decimals: Option<i16>,
    minimum: Option<String>,
    maximum: Option<String>,
    #[serde(default)]
    several: bool,
    /// The types that the form of a shared field names.
    #[serde(default)]
    pub types: Vec<Ulid>,
}

impl FieldForm {
    /// The rules of the settings depend on the kind, which is the one of the database for a field that exists.
    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let (kind, rules) = if request.route("field").is_some() {
            let field = Field::find(request.route_as::<Ulid>("field")?).await?;

            (field.map(|field| field.kind), rules)
        } else {
            let required = Rule::required().message("Choose a kind.");

            (self.kind, rules.field("kind", [required]))
        };
        let Some(kind) = kind else {
            return Ok(rules);
        };

        if let Some(longest) = kind.longest() {
            let is_isbn = kind == FieldKind::Text && self.format == Some(TextFormat::Isbn);
            return Ok(rules.field("max_length", [Rule::custom(Length { longest, is_isbn })]));
        }
        if kind != FieldKind::Number {
            return Ok(rules);
        }
        let decimals = self.decimals.unwrap_or_default().clamp(0, MOST_DECIMALS);
        let maximum = self.maximum.as_deref().and_then(numbers::read);

        Ok(rules
            .field(
                "decimals",
                [Rule::between(0, MOST_DECIMALS).message("Choose from 0 to 4 decimals.")],
            )
            .field(
                "minimum",
                [Rule::custom(Limit {
                    decimals,
                    highest: maximum,
                })],
            )
            .field(
                "maximum",
                [Rule::custom(Limit {
                    decimals,
                    highest: None,
                })],
            ))
    }
}

struct Length {
    longest: i32,
    is_isbn: bool,
}

impl ValidationRule for Length {
    async fn validate(&self, field: &Input<'_>) -> Result<(), RuleError> {
        let number = number(field)?;
        if !number.is_integer() {
            return Err(field.reject("Enter a whole number."));
        }
        if number < 1.into() || number > self.longest.into() {
            return Err(
                field.reject(Message::new("Enter a number from 1 to :max.").with("max", self.longest.to_string()))
            );
        }
        if self.is_isbn && number < SHORTEST_ISBN.into() {
            return Err(field.reject("An ISBN has at least 10 characters."));
        }

        Ok(())
    }
}

/// The minimum or the maximum of a number.
struct Limit {
    decimals: i16,
    highest: Option<Decimal>,
}

impl ValidationRule for Limit {
    async fn validate(&self, field: &Input<'_>) -> Result<(), RuleError> {
        let number = number(field)?;
        if numbers::digits(&number) > MOST_DIGITS {
            return Err(field.reject("Use 15 digits at most."));
        }
        if number.fractional_digit_count() > self.decimals.into() {
            return Err(field.reject("This number has more decimals than the field accepts."));
        }
        if self.highest.as_ref().is_some_and(|highest| number > *highest) {
            return Err(field.reject("The minimum can't be above the maximum."));
        }

        Ok(())
    }
}

fn number(field: &Input<'_>) -> Result<Decimal, RuleError> {
    let text = field.value.and_then(|value| value.as_str()).unwrap_or_default();

    numbers::read(text).ok_or_else(|| {
        if text.contains(',') && Locale::current() == Locale::En {
            field.reject("Write the number without a comma. Decimals come after a point.")
        } else {
            field.reject("Enter a number.")
        }
    })
}

impl From<FieldForm> for Choices {
    fn from(form: FieldForm) -> Self {
        Self {
            name: form.name.unwrap_or_default(),
            address: form.address.unwrap_or_default(),
            help: form.help,
            settings: Settings {
                max_length: form
                    .max_length
                    .as_deref()
                    .and_then(numbers::read)
                    .and_then(|length| length.to_i64()?.try_into().ok()),
                format: form.format,
                decimals: form.decimals,
                minimum: form.minimum.as_deref().and_then(numbers::read),
                maximum: form.maximum.as_deref().and_then(numbers::read),
                several: Some(form.several),
            },
        }
    }
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    space: Current<Space>,
    Params(params): Params<ItemTypeParams>,
    Valid(form): Valid<FieldForm>,
) -> laravel::Result<Redirect> {
    let kind = form.kind.or_abort(422)?;
    let required = form.required;
    let added = fields::add(&user, &space, params.r#type, kind, form.into(), required).await?;

    done(&space, params.r#type, added, lang::get!("The field was added."))
}

pub async fn edit(space: Current<Space>, Params(params): Params<FieldParams>) -> laravel::Result<Response> {
    let Found {
        item_type,
        place,
        field,
    } = match fields::find(&space, params.r#type, params.field).await? {
        Ok(found) => found,
        Err(refused) => return Ok(done(&space, params.r#type, Err(refused), String::new())?.into_response()),
    };
    head::merge(Head::new().title(lang::get!("Change a field")));

    let mut choices = for_form(&field);
    choices["required"] = json!(place.required);
    let page = inertia::render(
        "Spaces/Fields/Edit",
        props! {
            itemType => &item_type.plural_name,
            field => choices,
            sharedBy => field.is_shared().then(|| types_using(&field)),
            kinds => [field_kinds::describe(field.kind)],
            sharing => (!field.is_shared()).then(|| FIELD_SHARING.of_field(&space, item_type.id, field.id)),
            action => FIELD.of_field(&space, item_type.id, field.id),
            list => FIELDS.in_space_with(&space, item_type.id),
        },
    );

    Ok(page.into_response())
}

/// The choices of a field that exists, for its form.
pub fn for_form(field: &Field) -> Value {
    let settings = &field.settings;

    json!({
        "name": field.name,
        "address": field.address,
        "help": field.help,
        "maxLength": settings.max_length,
        "format": settings.format,
        "decimals": settings.decimals,
        "minimum": settings.minimum.as_ref().map(numbers::show),
        "maximum": settings.maximum.as_ref().map(numbers::show),
        "several": settings.several,
    })
}

/// The types that use a field, in their order, for a page to name them.
pub fn types_using(field: &Field) -> Vec<Value> {
    fields::types_of(field)
        .into_iter()
        .map(|item_type| json!({ "id": item_type.id, "name": item_type.plural_name }))
        .collect()
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    space: Current<Space>,
    Params(params): Params<FieldParams>,
    Valid(form): Valid<FieldForm>,
) -> laravel::Result<Redirect> {
    let required = form.required;
    let known = form.types.clone();
    let changed = fields::change(
        &user,
        &space,
        params.r#type,
        params.field,
        form.into(),
        required,
        &known,
    )
    .await?;

    done(&space, params.r#type, changed, lang::get!("The field was changed."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    space: Current<Space>,
    Params(params): Params<FieldParams>,
) -> laravel::Result<Redirect> {
    let removed = fields::remove(&user, &space, params.r#type, params.field).await?;
    let message = if removed.as_ref().is_ok_and(Field::is_shared) {
        lang::get!("The field was removed from this item type.")
    } else {
        lang::get!("The field was deleted.")
    };

    done(&space, params.r#type, removed.map(drop), message)
}

/// Go back to the list, with what happened. Someone else may have deleted the field or its type meanwhile.
pub fn done(space: &Space, type_id: Ulid, result: Result<(), Refused>, message: String) -> laravel::Result<Redirect> {
    let message = match result {
        Ok(()) => message,
        Err(Refused::TypeGone) => return type_gone(space),
        Err(refused) => explain(refused)?,
    };
    inertia::flash("toast", message)?;

    Ok(Redirect::to(FIELDS.in_space_with(space, type_id)))
}

/// What to tell people about a refusal. One that they can settle on the page keeps them there, as an error.
pub fn explain(refused: Refused) -> laravel::Result<String> {
    Ok(match refused {
        Refused::TypeGone => lang::get!("This item type no longer exists."),
        Refused::Gone => lang::get!("This field no longer exists."),
        Refused::NotHere => {
            lang::get!("This item type no longer has this field. It may still be in the shared fields.")
        }
        Refused::AlsoIn(types) => {
            invalid!(types => lang::get!(
                "Someone just added this field to :types. Nothing was changed: check, then confirm again.",
                types = types.join(", ")
            ));
        }
        Refused::Already => lang::get!("This item type already has this field."),
        Refused::Last(types) => lang::get!(
            "This field stays: it is the only one of :types. An item type keeps at least one.",
            types = types.join(", ")
        ),
        Refused::Taken { item_type, field } => {
            invalid!(address => lang::get!(
                "The field “:field” of “:item_type” has this address. Choose another one.",
                field = field,
                item_type = item_type
            ));
        }
    })
}
