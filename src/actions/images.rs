//! The images that users upload, on the default disk, each in its own folder: the original, exactly as uploaded, and
//! the reduced ones that the pages show. The row an image belongs to keeps it as an [`Image`].

use std::io::Cursor;

use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader};
use laravel::db::{self, TransactionOutcome};
use laravel::http::UploadedFile;
use laravel::str;
use laravel::validation::invalid;
use laravel::{storage, task};
use webp::Encoder;

use crate::models::Image;

/// The widths of the reduced images: a card's 128 px and 88 px, on screens of density 1, 2 and 3.
pub const WIDTHS: [u32; 3] = [128, 256, 384];

const FOLDER: &str = "images";
const MAX_BYTES: usize = 10 * 1024 * 1024;
/// Checked before decoding, so that a small file can't fill the memory.
const MAX_PIXELS: u64 = 64_000_000;
const QUALITY: f32 = 80.0;

/// What a form does to the image of what it saves.
pub enum ImageChange {
    Keep,
    Remove,
    /// With the contents of a new file.
    Replace(Vec<u8>),
}

impl ImageChange {
    /// From the fields of a form: a file wins over `remove`.
    pub async fn from_form(file: Option<UploadedFile>, remove: bool) -> laravel::Result<Self> {
        Ok(match file {
            Some(file) => Self::Replace(file.bytes().await?),
            None if remove => Self::Remove,
            None => Self::Keep,
        })
    }
}

/// Make `change` to the image `current`, within the transaction that writes its row. Returns the image to write, and
/// what happened to it for the activity log: `added`, `replaced` or `removed`. The files of the image that goes are
/// deleted once the transaction commits.
pub async fn apply(
    change: ImageChange,
    current: Option<Image>,
) -> laravel::Result<(Option<Image>, Option<&'static str>)> {
    let image = match change {
        ImageChange::Keep => return Ok((current, None)),
        ImageChange::Remove => None,
        ImageChange::Replace(contents) => Some(store(contents).await?),
    };
    let event = match (&current, &image) {
        (None, Some(_)) => Some("added"),
        (Some(_), Some(_)) => Some("replaced"),
        (Some(_), None) => Some("removed"),
        (None, None) => None,
    };
    delete_after_commit(current).await?;

    Ok((image, event))
}

/// Delete the files of `images` once the current transaction commits. A failure is only logged: the rows are saved.
pub async fn delete_after_commit(images: impl IntoIterator<Item = Image>) -> laravel::Result<()> {
    let folders: Vec<String> = images.into_iter().map(|image| folder(&image)).collect();
    if folders.is_empty() {
        return Ok(());
    }

    db::after_commit(async move || {
        for folder in folders {
            delete(&folder).await;
        }

        Ok(())
    })
    .await
}

/// Delete the files of every image.
pub async fn delete_all() -> laravel::Result<()> {
    storage::delete_directory(FOLDER).await
}

/// Where the reduced image of `width` is, or `None` when there is no such width.
pub fn reduced_path(image: &Image, width: u32) -> Option<String> {
    WIDTHS
        .contains(&width)
        .then(|| format!("{}/{width}.webp", folder(image)))
}

fn folder(image: &Image) -> String {
    format!("{FOLDER}/{}", image.id)
}

async fn delete(folder: &str) {
    if let Err(error) = storage::delete_directory(folder).await {
        tracing::error!(%error, folder, "The files of an image couldn't be deleted");
    }
}

/// Check and save a new image. Its files go if the current transaction rolls back. Refusals are errors on `image`.
async fn store(contents: Vec<u8>) -> laravel::Result<Image> {
    let format = image::guess_format(&contents).ok();
    let Some((format, extension)) = format.and_then(|format| Some((format, extension(format)?))) else {
        invalid!("image" => "errors.image_type");
    };
    if contents.len() > MAX_BYTES {
        invalid!("image" => "errors.image_size");
    }

    let (contents, reduced) = task::spawn_blocking(move || {
        let reduced = reduce(&contents, format);
        (contents, reduced)
    })
    .await?;
    let Some(reduced) = reduced else {
        invalid!("image" => "errors.image_unreadable");
    };

    let image = Image {
        id: str::ulid(),
        extension: extension.to_owned(),
        width: reduced.width,
        height: reduced.height,
    };
    let folder = folder(&image);
    delete_on_rollback(folder.clone())?;
    storage::put(&format!("{folder}/original.{extension}"), contents).await?;
    for (width, webp) in WIDTHS.into_iter().zip(reduced.files) {
        storage::put(&format!("{folder}/{width}.webp"), webp).await?;
    }

    Ok(image)
}

fn extension(format: ImageFormat) -> Option<&'static str> {
    match format {
        ImageFormat::Jpeg => Some("jpg"),
        ImageFormat::Png => Some("png"),
        ImageFormat::WebP => Some("webp"),
        _ => None,
    }
}

/// Watches the transaction rather than its result, which is also an error when only an after-commit callback failed.
fn delete_on_rollback(folder: String) -> laravel::Result<()> {
    let Some(transaction) = db::observe_transaction() else {
        return Ok(());
    };

    task::background(async move {
        if transaction.wait().await == TransactionOutcome::RolledBack {
            delete(&folder).await;
        }

        Ok(())
    })
}

/// The reduced images of an original, by width as in [`WIDTHS`], with the original's upright size.
struct Reduced {
    width: u32,
    height: u32,
    files: Vec<Vec<u8>>,
}

/// `None` when the image can't be read, or is too large. An animated image gives its first frame.
fn reduce(contents: &[u8], format: ImageFormat) -> Option<Reduced> {
    // The decoder fills what a cut JPEG misses with grey, where it refuses a cut PNG or WebP.
    if format == ImageFormat::Jpeg && !is_whole_jpeg(contents) {
        return None;
    }

    let mut decoder = ImageReader::with_format(Cursor::new(contents), format)
        .into_decoder()
        .ok()?;
    let (width, height) = decoder.dimensions();
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return None;
    }

    // The reduced images have no metadata to say how to turn them: a phone's photo is turned here.
    let orientation = decoder.orientation().ok()?;
    let mut original = DynamicImage::from_decoder(decoder).ok()?;
    original.apply_orientation(orientation);
    let original = if original.color().has_alpha() {
        DynamicImage::ImageRgba8(original.into_rgba8())
    } else {
        DynamicImage::ImageRgb8(original.into_rgb8())
    };

    let files = WIDTHS
        .into_iter()
        .map(|width| to_webp(&reduce_to(&original, width)))
        .collect::<Option<_>>()?;

    Some(Reduced {
        width: original.width(),
        height: original.height(),
        files,
    })
}

/// Whether a JPEG goes on to its end marker: walks its segments, which can hold a thumbnail with an end of its own. A
/// phone can add anything after it, like a short video.
fn is_whole_jpeg(contents: &[u8]) -> bool {
    const END: u8 = 0xd9;
    // Past the start marker.
    let mut rest = contents.get(2..).unwrap_or_default();

    loop {
        // Between segments are the pixels, where these pairs are no markers: an escaped 0xff and the restarts.
        let marker = rest
            .windows(2)
            .position(|pair| pair[0] == 0xff && !matches!(pair[1], 0x00 | 0xd0..=0xd7 | 0xff));
        let Some(segment) = marker.and_then(|marker| rest.get(marker + 1..)) else {
            return false;
        };
        let length = match segment {
            [END, ..] => return true,
            [_, high, low, ..] => usize::from(u16::from_be_bytes([*high, *low])),
            _ => return false,
        };
        rest = segment.get(1 + length..).unwrap_or_default();
    }
}

/// The image at most `width` wide, in its proportions.
fn reduce_to(image: &DynamicImage, width: u32) -> DynamicImage {
    if image.width() <= width {
        return image.clone();
    }

    let height = (u64::from(image.height()) * u64::from(width)).div_ceil(u64::from(image.width()));
    // Smaller than the image's own height, so it fits.
    let height = u32::try_from(height).unwrap_or(u32::MAX);

    image.resize_exact(width, height, FilterType::Lanczos3)
}

/// `None` when it's too high for a WebP, 16,383 px at most.
fn to_webp(image: &DynamicImage) -> Option<Vec<u8>> {
    let (width, height) = (image.width(), image.height());
    let encoder = match image {
        DynamicImage::ImageRgba8(pixels) => Encoder::from_rgba(pixels, width, height),
        DynamicImage::ImageRgb8(pixels) => Encoder::from_rgb(pixels, width, height),
        _ => return None,
    };

    Some(encoder.encode_simple(false, QUALITY).ok()?.to_vec())
}
