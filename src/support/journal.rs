//! What the journal of a space tells, in the language of the request.

use laravel::lang;
use serde::Serialize;
use serde_json::Value;

/// The order of the details. The others come after.
const FIELDS: [&str; 5] = ["name", "email", "role", "address", "language"];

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
        "email" => lang::get!("Email"),
        "role" => lang::get!("Role"),
        "address" => lang::get!("Address"),
        "language" => lang::get!("Language"),
        _ => field.to_owned(),
    }
}

fn text(field: &str, value: &Value) -> String {
    if let (Some(from), Some(to)) = (value.get("from"), value.get("to")) {
        return format!("{} → {}", text(field, from), text(field, to));
    }

    match (field, value) {
        (_, Value::Null) => "—".to_owned(),
        ("role" | "language", Value::String(code)) => choice(code),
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
        "fr" => lang::get!("French"),
        "en" => lang::get!("English"),
        _ => code.to_owned(),
    }
}
