use laravel::db;
use laravel::str::Ulid;
use laravel::validation::Validate;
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

/// The part of an image that shows in a frame: the square around it, in pixels of the original once upright.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Validate, db::Json)]
pub struct ImageCrop {
    #[validate(invalid = "errors.invalid")]
    pub x: u32,
    #[validate(invalid = "errors.invalid")]
    pub y: u32,
    #[validate(invalid = "errors.invalid")]
    pub size: u32,
}

impl ImageCrop {
    /// Whether it stays within `image` and is large enough: a third of its shorter side, or the reduced images that
    /// show it, 384 px wide at most, would look blurred.
    pub fn fits(self, image: &Image) -> bool {
        let ends_within = |start: u32, length: u32| u64::from(start) + u64::from(self.size) <= u64::from(length);
        let shorter_side = image.width.min(image.height);

        ends_within(self.x, image.width)
            && ends_within(self.y, image.height)
            && u64::from(self.size) * 3 >= u64::from(shorter_side)
    }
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
