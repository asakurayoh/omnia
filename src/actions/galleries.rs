//! The images of galleries. Each is sent on its own, before the form that saves it, and waits in `sent_images`: a form
//! of several images would be too heavy. The form then sends their ids, in their order.

use std::collections::{BTreeSet, HashMap, HashSet};

use laravel::db;
use laravel::model::create;
use laravel::prelude::*;
use laravel::str::Ulid;
use serde_json::{Map, Value, json};

use crate::actions::images::{self, Regeneration};
use crate::models::{
    Image, PropertyKind, PropertyValues, SentImage, SentValues, TypeProperty, User, ValueError, gallery_of,
};

/// How long an image waits for the form that saves it.
const DAYS: i64 = 1;

/// Check and save an image that the user sends, until they save what has it. Refusals are errors on `image`.
pub async fn send(user: &User, contents: Vec<u8>) -> laravel::Result<Image> {
    db::transaction(async move |_| {
        let image = images::store(contents).await?;
        create!(SentImage {
            id: image.id,
            user_id: Some(user.id),
            image: image.clone(),
        })
        .await?;

        Ok(image)
    })
    .await
}

/// Delete the images sent more than a day ago that nobody saved, with their files. The scheduler runs it daily.
pub async fn prune() -> laravel::Result<()> {
    db::transaction(async |_| {
        let expired = SentImage::query()
            .filter(SentImage::created_at.lt(laravel::now() - DAYS.days()))
            .order_by(SentImage::id)
            .lock_for_update()
            .get()
            .await?;
        forget(expired.iter().map(|sent| sent.id)).await?;

        images::delete_after_commit(expired.into_iter().map(|sent| sent.image)).await
    })
    .await
}

/// Make the reduced images of one that waits again, under a lock that keeps its files in place.
pub async fn regenerate_sent(id: Ulid) -> laravel::Result<Regeneration> {
    db::transaction(async move |_| {
        let sent = SentImage::query().shared_lock().find(id).await?;

        images::regenerate(sent.map(|sent| sent.image)).await
    })
    .await
}

/// They are no longer waiting: saved, or about to be deleted.
async fn forget(ids: impl IntoIterator<Item = Ulid>) -> laravel::Result<()> {
    let ids: Vec<Ulid> = ids.into_iter().collect();
    if !ids.is_empty() {
        SentImage::query().filter(SentImage::id.is_in(&ids)).delete().await?;
    }

    Ok(())
}

/// Where the images of the galleries of a form can come from: those that the item or the entity has, those of the one
/// it copies, and those that the same user just sent. The caller holds a lock on the rows of the first two.
#[derive(Default)]
pub struct Galleries {
    current: PropertyValues,
    original: PropertyValues,
    /// Each with the only property that can take it.
    sent: HashMap<Ulid, (Ulid, Image)>,
}

impl Galleries {
    /// Those of an item or an entity whose `current` values keep the same ones.
    pub fn kept(current: &PropertyValues) -> Self {
        Self {
            current: current.clone(),
            ..Self::default()
        }
    }

    /// Those that the form `values` can save, in place of the `current` ones, or in a copy of the `original` ones. No
    /// other save can take the images just sent until the end of the transaction.
    pub async fn hold(
        properties: &[impl TypeProperty],
        values: &SentValues,
        current: PropertyValues,
        original: PropertyValues,
    ) -> laravel::Result<Self> {
        let mut named = HashMap::new();
        for property in properties
            .iter()
            .filter(|property| property.kind() == PropertyKind::Gallery)
        {
            let ids = values.fields.get(&property.id().to_string()).and_then(Value::as_array);
            for id in ids.into_iter().flatten().filter_map(image_id) {
                named.entry(id).or_insert(property.id());
            }
        }
        for image in current.values().chain(original.values()).flat_map(gallery_of) {
            named.remove(&image.id);
        }
        let mut sent = HashMap::new();
        if let Some(sender) = values.sender
            && !named.is_empty()
        {
            for waiting in SentImage::query()
                .filter(SentImage::id.is_in(named.keys().copied().collect::<BTreeSet<_>>()))
                .filter(SentImage::user_id.eq(sender))
                .order_by(SentImage::id)
                .lock_for_update()
                .get()
                .await?
            {
                sent.insert(waiting.id, (named[&waiting.id], waiting.image));
            }
        }

        Ok(Self {
            current,
            original,
            sent,
        })
    }

    /// The images that the form names in the gallery `property`, in their order. One that comes from nowhere above has
    /// the same error whether it's gone or someone else's. A gallery with too many images, since its maximum was
    /// lowered, can lose some but takes no other.
    pub(super) fn checked(&self, property: &impl TypeProperty, value: &Value) -> Result<Value, ValueError> {
        let rows = value.as_array().ok_or("errors.invalid")?;
        let known: HashMap<Ulid, Image> = [&self.current, &self.original]
            .into_iter()
            .filter_map(|values| values.get(&property.id()))
            .flat_map(gallery_of)
            .map(|image| (image.id, image))
            .collect();

        let mut taken = HashSet::new();
        let mut images = Vec::with_capacity(rows.len());
        let mut errors = Vec::new();
        let mut has_new = false;
        for (position, row) in rows.iter().enumerate() {
            let Some(id) = image_id(row).filter(|id| taken.insert(*id)) else {
                errors.push((position, "errors.invalid".to_owned()));
                continue;
            };
            let sent = self.sent.get(&id).filter(|(taker, _)| *taker == property.id());
            has_new |= sent.is_some();
            match known.get(&id).or(sent.map(|(_, image)| image)) {
                Some(image) => images.push(json!(image)),
                None => errors.push((position, "errors.image_gone".to_owned())),
            }
        }
        if !errors.is_empty() {
            return Err(ValueError::Rows(errors));
        }

        let most = property.rules().cloned().unwrap_or_default().most_images();
        if has_new && images.len() > most as usize {
            let form = if most == 1 { "one" } else { "other" };
            return Err(format!("errors.gallery_full_{form}?count={most}").into());
        }

        Ok(images.into())
    }

    /// Make the files of `values`, once everything else is checked, within the transaction that writes them: the images
    /// of the original are copied, those just sent stop waiting, and the files of those that left go once it commits.
    /// Returns what the activity log keeps of it, as the properties of the entry: how many images each gallery gained
    /// and lost.
    pub async fn apply(self, values: &mut PropertyValues) -> laravel::Result<Map<String, Value>> {
        let mut changes = Map::new();
        let mut saved = Vec::new();
        let mut left = Vec::new();
        let properties: BTreeSet<Ulid> = self.current.keys().chain(values.keys()).copied().collect();

        for property in properties {
            let before = self.current.get(&property).map(gallery_of).unwrap_or_default();
            let mut after = values.get(&property).map(gallery_of).unwrap_or_default();
            if before == after {
                continue;
            }

            let removed: Vec<Image> = before
                .iter()
                .filter(|image| after.iter().all(|kept| kept.id != image.id))
                .cloned()
                .collect();
            let mut added = 0;
            for image in &mut after {
                if before.iter().any(|kept| kept.id == image.id) {
                    continue;
                }
                added += 1;
                if self.sent.contains_key(&image.id) {
                    saved.push(image.id);
                } else {
                    *image = images::copy(image).await?;
                }
            }
            if added > 0 || !removed.is_empty() {
                changes.insert(
                    property.to_string(),
                    json!({ "added": added, "removed": removed.len() }),
                );
            }
            if !after.is_empty() {
                values.insert(property, json!(after));
            }
            left.extend(removed);
        }

        forget(saved).await?;
        images::delete_after_commit(left).await?;

        Ok(if changes.is_empty() {
            Map::new()
        } else {
            Map::from_iter([("galleries".to_owned(), changes.into())])
        })
    }
}

fn image_id(value: &Value) -> Option<Ulid> {
    value.as_str()?.parse().ok()
}
