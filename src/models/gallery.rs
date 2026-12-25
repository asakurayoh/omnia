//! The galleries among the values of items and entities. The value of one is the list of its images, each an [`Image`],
//! which no other value looks like: they are found without the properties of the type.

use laravel::db::Json;
use serde::{Serialize, Serializer};
use serde_json::Value;

use crate::models::{Image, PropertyValues};

/// The images of `value` in their order, or none when it isn't a gallery.
pub fn gallery_of(value: &Value) -> Vec<Image> {
    if !is_gallery(value) {
        return Vec::new();
    }

    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|image| serde_json::from_value(image.clone()).ok())
        .collect()
}

/// The images of every gallery of `values`.
pub fn gallery_images(values: &PropertyValues) -> impl Iterator<Item = Image> {
    values.values().flat_map(gallery_of)
}

/// The `values` without the galleries: what the activity log keeps.
pub fn without_galleries(values: &PropertyValues) -> PropertyValues {
    values
        .iter()
        .filter(|(_, value)| !is_gallery(value))
        .map(|(property, value)| (*property, value.clone()))
        .collect()
}

/// Serialize the values of a model for the pages, whose galleries don't say the extensions of the originals, as
/// `Image::for_page`.
pub(super) fn values_for_page<S: Serializer>(values: &Json<PropertyValues>, serializer: S) -> Result<S::Ok, S::Error> {
    if !values.values().any(is_gallery) {
        return values.serialize(serializer);
    }

    let mut values = values.0.clone();
    for value in values.values_mut().filter(|value| is_gallery(value)) {
        for image in value.as_array_mut().into_iter().flatten() {
            if let Some(image) = image.as_object_mut() {
                image.remove("extension");
            }
        }
    }

    values.serialize(serializer)
}

/// Whether `value` is a list of images: only they have the extension of an original.
fn is_gallery(value: &Value) -> bool {
    value
        .as_array()
        .and_then(|list| list.first())
        .is_some_and(|image| image.get("extension").is_some())
}
