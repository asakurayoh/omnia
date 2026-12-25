//! The images that users upload, on the default disk, each in its own folder: the original, exactly as uploaded, and
//! the reduced ones that the pages show. The row an image belongs to keeps it as an [`Image`].

use std::io::Cursor;

use image::imageops::FilterType;
use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, RgbaImage};
use laravel::db::{self, TransactionOutcome};
use laravel::http::UploadedFile;
use laravel::str;
use laravel::stream::TryStreamExt;
use laravel::validation::invalid;
use laravel::{storage, task};
use serde_json::{Map, Value};
use webp::Encoder;

use crate::models::Image;

/// The widths of the reduced images: a card's 128 px and 88 px, on screens of density 1, 2 and 3, then [`LARGEST`]. A
/// change of these, of the quality or of the format goes with the steps of `docs/images.md`, or browsers keep the images
/// they have.
pub const WIDTHS: [u32; 4] = [128, 256, 384, LARGEST];
/// The width of the image that opens over a page, which no list loads.
const LARGEST: u32 = 1280;
/// The highest WebP there can be.
const MAX_WEBP_HEIGHT: u32 = 16_383;

const FOLDER: &str = "images";
pub const MAX_BYTES: usize = 10 * 1024 * 1024;
/// Checked before decoding, so that a small file can't fill the memory.
const MAX_PIXELS: u64 = 64_000_000;
const QUALITY: f32 = 80.0;

/// What a form does to the image of what it saves.
pub enum ImageChange {
    Keep,
    Remove,
    /// With the contents of a new file.
    Replace(Vec<u8>),
    /// With a copy of the files of this one, which another row has. The caller holds a lock on that row, so that the
    /// files stay while they're copied.
    Copy(Image),
}

/// What came of making the reduced images of an image again. When its original, whose path is given, can't be used,
/// they stay as they were.
#[derive(Debug, PartialEq, Eq)]
pub enum Regeneration {
    Done,
    /// It was removed in the meantime.
    NoImage,
    MissingOriginal(String),
    UnreadableOriginal(String),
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

    /// A copy of the image of the `original` that a form names. One that has none, that is gone or that the user can't
    /// see gets the same refusal, so that the answer never tells them apart.
    pub fn copy_of(original: Option<Image>) -> laravel::Result<Self> {
        let Some(image) = original else {
            invalid!("image" => "errors.image_to_copy");
        };

        Ok(Self::Copy(image))
    }
}

/// Write a small file where the images go, then delete it, to know whether Omnia can.
pub async fn try_writing() -> laravel::Result<()> {
    let file = format!("{FOLDER}/.write-test-{}", str::random(16));
    storage::put(&file, "").await?;

    storage::delete(&file).await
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
        ImageChange::Copy(original) => Some(copy(&original).await?),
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

/// The properties of an activity log entry that say what happened to an image, from what [`apply`] returned.
pub fn logged(event: Option<&'static str>) -> Map<String, Value> {
    event
        .map(|event| ("image".to_owned(), event.into()))
        .into_iter()
        .collect()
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

fn original_path(image: &Image) -> String {
    format!("{}/original.{}", folder(image), image.extension)
}

async fn delete(folder: &str) {
    if let Err(error) = storage::delete_directory(folder).await {
        tracing::error!(%error, folder, "The files of an image couldn't be deleted");
    }
}

/// Check a new image without saving it, and return it. Refusals are errors on `image`, as when a form is saved.
pub async fn check(contents: Vec<u8>) -> laravel::Result<Vec<u8>> {
    Ok(read(contents).await?.contents)
}

/// A new image, once checked.
struct Read {
    contents: Vec<u8>,
    extension: &'static str,
    reduced: Reduced,
}

async fn read(contents: Vec<u8>) -> laravel::Result<Read> {
    let format = image::guess_format(&contents).ok();
    let Some((format, extension)) = format.and_then(|format| Some((format, extension(format)?))) else {
        invalid!("image" => "errors.image_type");
    };
    if contents.len() > MAX_BYTES {
        invalid!("image" => "errors.image_size");
    }

    let (contents, reduced) = reduce_in_background(contents, format).await?;
    let Some(reduced) = reduced else {
        invalid!("image" => "errors.image_unreadable");
    };

    Ok(Read {
        contents,
        extension,
        reduced,
    })
}

/// Check and save a new image. Its files go if the current transaction rolls back. Refusals are errors on `image`.
pub(super) async fn store(contents: Vec<u8>) -> laravel::Result<Image> {
    let Read {
        contents,
        extension,
        reduced,
    } = read(contents).await?;

    let image = Image {
        id: str::ulid(),
        extension: extension.to_owned(),
        width: reduced.width,
        height: reduced.height,
    };
    let folder = folder(&image);
    delete_on_rollback(folder.clone())?;
    storage::put(&original_path(&image), contents).await?;
    put_reduced(&folder, reduced).await?;

    Ok(image)
}

/// Copy the files of `original` to a new image, so that deleting one leaves the other whole. They go if the current
/// transaction rolls back. The copy lacks the files that `original` lacks: `images:regenerate` reports both, or makes
/// their reduced images again.
pub(super) async fn copy(original: &Image) -> laravel::Result<Image> {
    let image = Image {
        id: str::ulid(),
        ..original.clone()
    };
    delete_on_rollback(folder(&image))?;

    let reduced = WIDTHS
        .into_iter()
        .filter_map(|width| Some((reduced_path(original, width)?, reduced_path(&image, width)?)));
    for (from, to) in reduced.chain([(original_path(original), original_path(&image))]) {
        match storage::copy(&from, &to).await {
            Err(error) if error.is::<storage::NotFound>() => {
                tracing::warn!(from, "A file of an image to copy is missing");
            }
            copied => copied?,
        }
    }

    Ok(image)
}

/// Make the reduced images of `image` again from its original, and delete those of the widths that are no longer in
/// [`WIDTHS`]. The caller holds a lock on the image's row until this ends: its files are deleted only after a change of
/// the row, so a folder being deleted never comes back.
pub async fn regenerate(image: Option<Image>) -> laravel::Result<Regeneration> {
    let Some(image) = image else {
        return Ok(Regeneration::NoImage);
    };
    let original = original_path(&image);

    let contents = match storage::get_with_limit(&original, MAX_BYTES as u64).await {
        Ok(contents) => contents,
        Err(error) if error.is::<storage::NotFound>() => return Ok(Regeneration::MissingOriginal(original)),
        Err(error) => {
            tracing::error!(%error, original, "The original of an image couldn't be read");
            return Ok(Regeneration::UnreadableOriginal(original));
        }
    };
    let reduced = match ImageFormat::from_extension(&image.extension) {
        Some(format) => reduce_in_background(contents, format).await?.1,
        None => None,
    };
    let Some(reduced) = reduced else {
        return Ok(Regeneration::UnreadableOriginal(original));
    };

    let folder = folder(&image);
    put_reduced(&folder, reduced).await?;
    delete_other_widths(&folder).await?;

    Ok(Regeneration::Done)
}

async fn reduce_in_background<T>(contents: T, format: ImageFormat) -> laravel::Result<(T, Option<Reduced>)>
where
    T: AsRef<[u8]> + Send + 'static,
{
    Ok(task::spawn_blocking(move || {
        let reduced = reduce(contents.as_ref(), format);
        (contents, reduced)
    })
    .await?)
}

/// Each file replaces the one before it whole: `storage::put` writes beside it, then moves it into place.
async fn put_reduced(folder: &str, reduced: Reduced) -> laravel::Result<()> {
    for (width, webp) in WIDTHS.into_iter().zip(reduced.files) {
        storage::put(&format!("{folder}/{width}.webp"), webp).await?;
    }

    Ok(())
}

/// The original can be a WebP too: only a width names a reduced image.
async fn delete_other_widths(folder: &str) -> laravel::Result<()> {
    let files: Vec<String> = storage::files(folder)?.try_collect().await?;

    for file in files {
        let width = file
            .rsplit('/')
            .next()
            .and_then(|name| name.strip_suffix(".webp")?.parse::<u32>().ok());
        if width.is_some_and(|width| !WIDTHS.contains(&width)) {
            storage::delete(&file).await?;
        }
    }

    Ok(())
}

fn extension(format: ImageFormat) -> Option<&'static str> {
    match format {
        ImageFormat::Jpeg => Some("jpg"),
        ImageFormat::Png => Some("png"),
        ImageFormat::WebP => Some("webp"),
        ImageFormat::Avif => Some("avif"),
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

    let original = match format {
        ImageFormat::Avif => decode_avif(contents)?,
        _ => decode(contents, format)?,
    };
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

/// The image upright, or `None` as for [`reduce`].
fn decode(contents: &[u8], format: ImageFormat) -> Option<DynamicImage> {
    let mut decoder = ImageReader::with_format(Cursor::new(contents), format)
        .into_decoder()
        .ok()?;
    let (width, height) = decoder.dimensions();
    if is_too_large(width, height) {
        return None;
    }

    // The reduced images have no metadata to say how to turn them: a phone's photo is turned here.
    let orientation = decoder.orientation().ok()?;
    let mut image = DynamicImage::from_decoder(decoder).ok()?;
    image.apply_orientation(orientation);

    Some(image)
}

/// [`decode`] for an AVIF, which `image` only reads with a C library. The decoder turns and mirrors the image itself.
fn decode_avif(contents: &[u8]) -> Option<DynamicImage> {
    let header = heifer::read_info(contents).ok()?;
    if is_too_large(header.width, header.height) {
        return None;
    }

    // The header can lie: the decoder holds the image data to the same limit. Colours it can't convert to sRGB stay as
    // they are, rather than refusing the image.
    let options = heifer::Options::new()
        .with_max_pixels(MAX_PIXELS)
        .with_max_threads(1)
        .with_fallback_to_coded_color(true);
    let decoded = heifer::decode_srgb_rgba8(contents, &options).ok()?;
    let has_alpha = decoded.has_alpha;
    let image = DynamicImage::ImageRgba8(RgbaImage::from_raw(decoded.width, decoded.height, decoded.data)?);

    Some(if has_alpha { image } else { image.into_rgb8().into() })
}

fn is_too_large(width: u32, height: u32) -> bool {
    u64::from(width) * u64::from(height) > MAX_PIXELS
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

/// The image at most `width` wide, in its proportions. [`LARGEST`] is narrower for an image that would be too high for a
/// WebP: the other widths alone decide what is refused.
fn reduce_to(image: &DynamicImage, width: u32) -> DynamicImage {
    let width = if width == LARGEST {
        width.min(widest_webp(image))
    } else {
        width
    };
    if image.width() <= width {
        return image.clone();
    }

    let height = (u64::from(image.height()) * u64::from(width)).div_ceil(u64::from(image.width()));
    // Smaller than the image's own height, so it fits.
    let height = u32::try_from(height).unwrap_or(u32::MAX);

    image.resize_exact(width, height, FilterType::Lanczos3)
}

/// How wide the image can be before it's too high for a WebP.
fn widest_webp(image: &DynamicImage) -> u32 {
    let width = u64::from(image.width()) * u64::from(MAX_WEBP_HEIGHT) / u64::from(image.height());

    // Never 0, for the narrowest images.
    u32::try_from(width).unwrap_or(u32::MAX).max(1)
}

/// `None` when it's higher than [`MAX_WEBP_HEIGHT`].
fn to_webp(image: &DynamicImage) -> Option<Vec<u8>> {
    let (width, height) = (image.width(), image.height());
    let encoder = match image {
        DynamicImage::ImageRgba8(pixels) => Encoder::from_rgba(pixels, width, height),
        DynamicImage::ImageRgb8(pixels) => Encoder::from_rgb(pixels, width, height),
        _ => return None,
    };

    Some(encoder.encode_simple(false, QUALITY).ok()?.to_vec())
}
