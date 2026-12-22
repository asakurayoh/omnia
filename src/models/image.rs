use laravel::db;
use laravel::str::Ulid;
use serde::ser::SerializeStruct;
use serde::{Deserialize, Serialize, Serializer};

/// An image as the row it belongs to keeps it; `actions::images` makes its files and deletes them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, db::Json)]
pub struct Image {
    /// Its folder's name. A replacement gets another one, so an address always gives the same image.
    pub id: Ulid,
    /// The original's.
    pub extension: String,
    /// The original's size, once upright.
    pub width: u32,
    pub height: u32,
}

impl Image {
    /// Serialize a model's image for the pages, which don't get the original's extension: no route serves it.
    pub(super) fn for_page<S: Serializer>(image: &Option<Self>, serializer: S) -> Result<S::Ok, S::Error> {
        let Some(image) = image else {
            return serializer.serialize_none();
        };

        let mut fields = serializer.serialize_struct("Image", 3)?;
        fields.serialize_field("id", &image.id)?;
        fields.serialize_field("width", &image.width)?;
        fields.serialize_field("height", &image.height)?;
        fields.end()
    }
}
