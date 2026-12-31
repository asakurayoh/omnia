//! What the journal of a space tells, in the language of the request.

use laravel::lang;
use serde::Serialize;
use serde_json::Value;

use crate::support::{field_kinds, icons, numbers};

/// The order of the details. The others come after.
const FIELDS: [&str; 24] = [
    "name",
    "item_type",
    "item_types",
    "singular_name",
    "email",
    "role",
    "change",
    "after",
    "address",
    "type_address",
    "field_address",
    "gender",
    "icon",
    "language",
    "end",
    "kind",
    "help",
    "required",
    "max_length",
    "format",
    "decimals",
    "minimum",
    "maximum",
    "several",
];

/// What an action is called, or `None` for one that has no title here: the page then shows its code.
pub fn title(action: &str) -> Option<String> {
    Some(match action {
        "space.created" => lang::get!("Space created"),
        "space.changed" => lang::get!("Space changed"),
        "space.closed" => lang::get!("Space closed"),
        "space.reopened" => lang::get!("Space reopened"),
        "space.deleted" => lang::get!("Space deleted"),
        "space.restored" => lang::get!("Space restored"),
        "invitation.sent" => lang::get!("Invitation sent"),
        "invitation.sent_again" => lang::get!("Invitation sent again"),
        "invitation.cancelled" => lang::get!("Invitation cancelled"),
        "member.joined" => lang::get!("Invitation accepted"),
        "member.role_changed" => lang::get!("Role changed"),
        "member.removed" => lang::get!("Person removed from the space"),
        "member.left" => lang::get!("Departure from the space"),
        "manager_request.sent" => lang::get!("Request about a manager sent"),
        "manager_request.cancelled" => lang::get!("Request about a manager cancelled"),
        "manager_request.accepted" => lang::get!("Request accepted by the manager"),
        "manager_request.refused" => lang::get!("Request refused by the manager"),
        "manager_request.approved" => lang::get!("Request accepted by an administrator of the site"),
        "manager_request.rejected" => lang::get!("Request refused by an administrator of the site"),
        "manager_request.ended" => lang::get!("Request about a manager ended"),
        "item_type.created" => lang::get!("Item type created"),
        "item_type.changed" => lang::get!("Item type changed"),
        "item_type.deleted" => lang::get!("Item type deleted"),
        "field.created" => lang::get!("Field added"),
        "field.changed" => lang::get!("Field changed"),
        "field.deleted" => lang::get!("Field deleted"),
        "shared_field.shared" => lang::get!("Field shared"),
        "shared_field.created" => lang::get!("Shared field created"),
        "shared_field.added" => lang::get!("Shared field added to an item type"),
        "shared_field.changed" => lang::get!("Shared field changed"),
        "shared_field.removed" => lang::get!("Shared field removed from an item type"),
        "shared_field.deleted" => lang::get!("Shared field deleted"),
        "visit.started" => lang::get!("Visit of an administrator of the site started"),
        "visit.ended" => lang::get!("Visit of an administrator of the site ended"),
        _ => return None,
    })
}

/// A detail of an entry, like the role of an invitation.
#[derive(Debug, PartialEq, Serialize)]
pub struct Detail {
    pub label: String,
    pub value: String,
}

/// The details of any entry, even with fields that have no label here.
pub fn details(details: &Value) -> Vec<Detail> {
    let Some(details) = details.as_object() else {
        return Vec::new();
    };
    let mut fields: Vec<_> = details.iter().collect();
    fields.sort_by_key(|(field, _)| FIELDS.iter().position(|known| known == field).unwrap_or(FIELDS.len()));

    fields
        .into_iter()
        .map(|(field, value)| Detail {
            label: label(field),
            value: text(field, value),
        })
        .collect()
}

fn label(field: &str) -> String {
    match field {
        "name" => lang::get!("Name"),
        "singular_name" => lang::get!("Singular name"),
        "email" => lang::get!("Email"),
        "role" => lang::get!("Role"),
        "change" => lang::get!("Change requested"),
        "after" => lang::get!("Decided after"),
        "address" | "type_address" | "field_address" => lang::get!("Address"),
        "gender" => lang::get!("Grammatical gender"),
        "icon" => lang::get!("Icon"),
        "language" => lang::get!("Language"),
        "end" => lang::get!("Reason"),
        "item_type" => lang::get!("Item type"),
        "item_types" => lang::get!("Item types"),
        "kind" => lang::get!("Kind"),
        "help" => lang::get!("Help text"),
        "required" => lang::get!("Required"),
        "max_length" => lang::get!("Maximum length"),
        "format" => lang::get!("Format"),
        "decimals" => lang::get!("Decimals"),
        "minimum" => lang::get!("Minimum"),
        "maximum" => lang::get!("Maximum"),
        "several" => lang::get!("Several values"),
        _ => field.to_owned(),
    }
}

fn text(field: &str, value: &Value) -> String {
    if let (Some(from), Some(to)) = (value.get("from"), value.get("to")) {
        return format!("{} → {}", text(field, from), text(field, to));
    }

    match (field, value) {
        (_, Value::Null) => "—".to_owned(),
        ("role" | "change" | "after" | "gender" | "language" | "end" | "format", Value::String(code)) => choice(code),
        ("kind", kind) => serde_json::from_value(kind.clone())
            .map_or_else(|_| kind.to_string(), |kind| field_kinds::describe(kind).title),
        ("minimum" | "maximum", Value::String(number)) => number
            .parse()
            .map_or_else(|_| number.clone(), |number| numbers::show(&number)),
        (_, Value::Bool(true)) => lang::get!("Yes"),
        (_, Value::Bool(false)) => lang::get!("No"),
        ("item_types", Value::Array(names)) if names.is_empty() => "—".to_owned(),
        ("item_types", Value::Array(names)) => names.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", "),
        ("icon", Value::String(name)) => icons::title(name).unwrap_or_else(|| name.clone()),
        ("address", Value::String(address)) => format!("/{address}"),
        (_, Value::String(text)) => text.clone(),
        _ => value.to_string(),
    }
}

fn choice(code: &str) -> String {
    match code {
        "manager" => lang::get!("Manager"),
        "member" => lang::get!("Member"),
        "reader" => lang::get!("Reader"),
        "removal" => lang::get!("Removal from the space"),
        "refusal" => lang::get!("A refusal"),
        "silence" => lang::get!("7 days without an answer"),
        "departure" => lang::get!("They left"),
        "hour" => lang::get!("The hour passed"),
        "right" => lang::get!("They are no longer an administrator of the site"),
        "membership" => lang::get!("They are a member of the space"),
        "masculine" => lang::get!("Masculine"),
        "feminine" => lang::get!("Feminine"),
        "isbn" => lang::get!("ISBN"),
        "barcode" => lang::get!("Barcode"),
        "email" => lang::get!("Email"),
        "fr" => lang::get!("French"),
        "en" => lang::get!("English"),
        _ => code.to_owned(),
    }
}
