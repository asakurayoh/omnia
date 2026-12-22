//! Reading the forms that may hold a file.

use std::collections::HashMap;

use laravel::validation::invalid;
use serde_json::Value;

/// The `values` field of the form of an item or an entity, by property id. A form with a file turns every field
/// into text, so it sends them as JSON text instead, to keep numbers and yes/no what they are.
pub fn values(field: Value) -> laravel::Result<HashMap<String, Value>> {
    let values = match field {
        Value::Null => Some(HashMap::new()),
        Value::Object(values) => Some(values.into_iter().collect()),
        Value::String(text) => serde_json::from_str(&text).ok().map(trimmed),
        _ => None,
    };
    let Some(values) = values else {
        invalid!("values" => "errors.invalid");
    };

    Ok(values)
}

/// `TrimStrings` trims the fields of a form, not what is inside JSON text: done here, at every depth as it does, so
/// that both forms save the same.
fn trimmed(mut values: HashMap<String, Value>) -> HashMap<String, Value> {
    values.values_mut().for_each(trim);

    values
}

fn trim(value: &mut Value) {
    match value {
        Value::String(text) => {
            let kept = text.trim_matches(|character: char| character.is_whitespace() || character == '\0');
            *text = kept.to_owned();
        }
        Value::Array(list) => list.iter_mut().for_each(trim),
        Value::Object(fields) => fields.values_mut().for_each(trim),
        _ => {}
    }
}
