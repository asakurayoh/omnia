use std::collections::{BTreeMap, HashMap};

use laravel::auth::policy;
use laravel::db;
use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::pagination::Paginator;
use laravel::str::Ulid;
use laravel::time::Timestamp;
use laravel::validation::InvalidInput;
use serde_json::{Map, Value};
use spatie_activitylog::{ActivityDraft, ActivityModel, LogOptions};

use crate::models::{ItemType, ItemTypeProperty, LogName, User};

const PER_PAGE: u64 = 30;

/// The values of an item, keyed by property id. Empty values are left out; `0` and `false` are values.
pub type ItemValues = BTreeMap<Ulid, Value>;

/// One thing of a user's collection, like a book, with a value for some of its type's properties.
#[model]
pub struct Item {
    pub id: Ulid,
    #[serde(skip)]
    pub user_id: u64,
    pub item_type_id: Ulid,
    pub values: Json<ItemValues>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub item_type: BelongsTo<ItemType>,
}

impl Item {
    /// A page of the user's items, newest first.
    pub async fn of(user: &User) -> laravel::Result<Paginator<Self>> {
        Self::query()
            .filter(Self::user_id.eq(user.id))
            .order_by(Self::created_at.desc())
            .order_by(Self::id.desc())
            .paginate(PER_PAGE)
            .await
    }

    /// How many items, of every user, have a value for each property, by property id; only properties with values
    /// are there. Of one type's properties when `item_type` is given.
    pub async fn counts_by_property(item_type: Option<Ulid>) -> laravel::Result<HashMap<Ulid, u64>> {
        let item_type = item_type.map(|id| id.to_string());
        let rows = db::query!(
            r#"SELECT key, COUNT(*) AS items
               FROM items CROSS JOIN LATERAL jsonb_object_keys(items."values") AS key
               WHERE {item_type}::text IS NULL OR items.item_type_id = {item_type}
               GROUP BY key"#
        )
        .select()
        .await?;

        let mut counts = HashMap::with_capacity(rows.len());
        for row in rows {
            let key: String = row.try_get("key")?;
            let items: i64 = row.try_get("items")?;
            if let Ok(property) = key.parse() {
                counts.insert(property, items.unsigned_abs());
            }
        }

        Ok(counts)
    }

    /// The values a form sent, keyed by property id, checked against the type's `properties`: each must be one of
    /// them and valid for its kind, and the required ones must have a value. Empty values are dropped. Errors are
    /// keyed `values.<property id>`, so they show under their field.
    pub fn resolve_values(
        properties: &[ItemTypeProperty],
        mut fields: HashMap<String, Value>,
    ) -> laravel::Result<ItemValues> {
        let mut errors = InvalidInput::new();
        let mut values = ItemValues::new();

        for property in properties {
            let field = format!("values.{}", property.id);
            match fields.remove(&property.id.to_string()) {
                Some(value) if !is_empty(&value) => match property.kind.check(&value) {
                    Ok(()) => {
                        values.insert(property.id, value);
                    }
                    Err(message) => {
                        errors.add(field, message);
                    }
                },
                _ if property.required => {
                    errors.add(field, "errors.required");
                }
                _ => {}
            }
        }

        for key in fields.into_keys() {
            errors.add(format!("values.{key}"), "errors.invalid");
        }

        if !errors.is_empty() {
            return Err(errors.into());
        }

        Ok(values)
    }
}

/// Only `null` and a text of nothing but spaces are empty, as in `resources/js/lib/item-header.ts`.
fn is_empty(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(text) => text.trim().is_empty(),
        _ => false,
    }
}

#[factory(Item)]
pub struct ItemFactory;

impl ItemFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Item> {
        create!(Item {
            user: User::factory(),
            item_type: ItemType::factory(),
            values: ItemValues::new(),
        })
    }
}

impl ActivityModel for Item {
    fn get_activitylog_options(&self) -> LogOptions {
        LogName::Items.options().log_only(["values"])
    }

    // The entry names the item's type and its properties as they were, so it still reads once they're renamed or
    // gone. `actions::items` loads the type with its properties before every write.
    fn before_activity_logged(&self, activity: &mut ActivityDraft, _event: &str) -> spatie_activitylog::Result<()> {
        let Some(item_type) = self.item_type.try_loaded() else {
            return Ok(());
        };

        activity
            .properties
            .insert("item_type_id".into(), item_type.id.to_string().into());
        activity
            .properties
            .insert("singular".into(), item_type.singular.clone().into());
        activity
            .properties
            .insert("gender".into(), serde_json::to_value(item_type.gender)?);
        if let Some(properties) = item_type.properties.try_loaded() {
            let labels: Map<String, Value> = properties
                .iter()
                .map(|property| (property.id.to_string(), property.label.clone().into()))
                .collect();
            activity.properties.insert("labels".into(), labels.into());
        }

        Ok(())
    }
}

/// A user sees and changes only their own items.
pub struct ItemPolicy;

#[policy]
impl ItemPolicy {
    pub fn manage(user: &User, item: &Item) -> bool {
        item.user_id == user.id
    }
}
