//! What an AI assistant adds and edits, in two steps: it prepares changes, which saves nothing and gives the review that
//! its user must approve, then it confirms them, which saves exactly those, all or none.
//!
//! - Preparing makes the changes for real, with the actions of the forms, in a transaction that is rolled back. So the
//!   review says what will be saved, and nothing the forms refuse gets through.
//! - The changes are kept as they were sent, until they're confirmed or expire, with the version of every item they edit
//!   and of every type they use. Confirming is refused once one of these differs, or once the review would say
//!   something else, like the new name of an author.
//! - Their images wait in a folder of their own, outside that of the saved images, already checked.
//!
//! Nothing here deletes anything of a user, changes an entity or removes an image.

use std::collections::{BTreeMap, HashMap, HashSet};

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use laravel::db::{self, Json};
use laravel::model::create;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::storage;
use laravel::str::{self, Ulid};
use laravel::stream::{self, StreamExt, TryStreamExt};
use laravel::time::Timestamp;
use laravel::validation::InvalidInput;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::actions::images::{self, ImageChange};
use crate::actions::{entities, item_links, items};
use crate::mcp::{Catalog, Refused, explained, review, sentence};
use crate::models::{
    Assistant, AssistantReview, Entity, EntityType, Item, ItemType, PropertyKind, SentValues, TypeProperty, User,
    as_stored_now, gallery_of,
};
use crate::support::downloads;

/// The images of the reviews, each in the folder of its own.
const FOLDER: &str = "assistant-reviews";
const MOST_CHANGES: usize = 50;
const LIFETIME_MINUTES: i64 = 60;
/// A file goes through the reverse proxy, which limits the message it's in.
const LARGEST_FILE: usize = 8 * 1024 * 1024;
const DOWNLOADS_AT_ONCE: usize = 4;

/// Reviews per user: each one can download images, which then wait on the disk.
const REVIEWS: Limit = Limit::per_hour(30);

/// The changes that an assistant sends. `I` is an image: sent, or waiting on the disk.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Changes<I> {
    #[serde(default = "Vec::new")]
    entities: Vec<NewEntity>,
    #[serde(default = "Vec::new")]
    items: Vec<NewItem<I>>,
    #[serde(default = "Vec::new")]
    edits: Vec<ItemEdit<I>>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct NewEntity {
    /// What the other changes of the review call it, before it has an id.
    #[serde(rename = "ref")]
    reference: Option<String>,
    #[serde(rename = "type")]
    entity_type: String,
    /// By the slug of their property, like those of an item.
    values: Map<String, Value>,
    /// Whether the user wants another entity with the same title.
    #[serde(default)]
    allow_same_title: bool,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct NewItem<I> {
    #[serde(rename = "type")]
    item_type: String,
    values: Map<String, Value>,
    image: Option<I>,
}

/// Changes only the values it names, and the image if it has one.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ItemEdit<I> {
    id: Ulid,
    #[serde(default)]
    values: Map<String, Value>,
    image: Option<I>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SentImage {
    /// Its web address.
    Url(String),
    /// Its file, in Base64.
    Data(String),
}

/// The name of the file of an image in the folder of its review.
#[derive(Debug, Serialize, Deserialize)]
#[serde(transparent)]
struct Waiting(String);

pub struct Prepared {
    pub id: Ulid,
    pub expires_at: Timestamp,
    pub text: String,
}

/// What a review adds and edits, as saved or as it would be.
pub struct Written {
    pub entities: Vec<Entity>,
    pub items: Vec<Item>,
    /// Each item before and after.
    pub edits: Vec<(Item, Item)>,
}

/// Check the changes and keep them until they're confirmed, without saving anything they change.
pub async fn prepare(user: &User, assistant: &Assistant, sent: Changes<SentImage>) -> laravel::Result<Prepared> {
    if rate_limit::attempt(&format!("assistant-reviews:{}", user.id), REVIEWS)
        .await?
        .is_err()
    {
        return Err(Refused::new("There were too many reviews in the last hour. Try again later.").into());
    }
    sent.check_shape()?;
    let (changes, images) = sent.set_images_aside();

    let mut transaction = db::begin().await?;
    let tried = transaction
        .scope(async |_| {
            let plan = Plan::open(user, &changes).await?;
            let written = plan.write(user, None).await?;

            Ok((plan.text(&written).await?, plan.versions))
        })
        .await;
    transaction.rollback().await?;
    let (text, versions) = tried?;

    let id = str::ulid();
    let kept = async {
        keep_images(&folder(id), images).await?;

        create!(AssistantReview {
            id,
            assistant_id: assistant.id,
            changes: Json(serde_json::to_value(&changes)?),
            versions: Json(serde_json::to_value(&versions)?),
            text,
            expires_at: laravel::now().plus(LIFETIME_MINUTES.minutes()),
        })
        .await
    }
    .await;

    match kept {
        Ok(review) => Ok(Prepared {
            id,
            expires_at: review.expires_at,
            text: review.text,
        }),
        Err(error) => {
            delete_folder(&folder(id)).await;
            Err(error)
        }
    }
}

/// Save the changes of the review `id`, all or none. It works once.
pub async fn confirm(user: &User, assistant: &Assistant, id: Ulid) -> laravel::Result<Written> {
    db::transaction(async |_| {
        // Before the review, as whatever ends the assistant's access does: an email change locks the user too. Saving an
        // item only needs the user to stay, which this lock allows.
        db::query!("SELECT id FROM users WHERE id = {user.id} FOR NO KEY UPDATE")
            .select()
            .await?;
        let Some(review) = AssistantReview::query()
            .filter(AssistantReview::id.eq(id))
            .filter(AssistantReview::assistant_id.eq(assistant.id))
            .filter(AssistantReview::expires_at.gt(laravel::now()))
            .lock_for_update()
            .first()
            .await?
        else {
            return Err(Refused::new(
                "No review with this id is waiting. It works once, for an hour, and only for the assistant that \
                 prepared it. Prepare the changes again and show the user the new review.",
            )
            .into());
        };

        let changes: Changes<Waiting> = serde_json::from_value(review.changes.0.clone())?;
        let plan = Plan::open(user, &changes).await?;
        if serde_json::to_value(&plan.versions)? != review.versions.0 {
            return Err(changed_since().into());
        }

        let folder = folder(review.id);
        let written = plan.write(user, Some(&folder)).await?;
        // The versions leave out the entities that the changes link to, which anyone can rename.
        if plan.text(&written).await? != review.text {
            return Err(changed_since().into());
        }
        review.delete().await?;
        db::after_commit(async move || {
            delete_folder(&folder).await;
            Ok(())
        })
        .await?;

        Ok(written)
    })
    .await
}

/// Delete the reviews that expired, and the images of those that are gone, like the ones of a disconnected assistant.
/// The scheduler runs it every hour.
pub async fn prune() -> laravel::Result<()> {
    AssistantReview::query()
        .filter(AssistantReview::expires_at.le(laravel::now()))
        .delete()
        .await?;

    let waiting: HashSet<Ulid> = AssistantReview::query()
        .pluck(AssistantReview::id)
        .await?
        .into_iter()
        .collect();
    let folders: Vec<String> = storage::directories(FOLDER)?.try_collect().await?;
    // The images of a review are there a little before it is.
    let oldest = laravel::now().minus(LIFETIME_MINUTES.minutes()).timestamp();
    for folder in folders {
        let id = folder.rsplit('/').next().and_then(|name| name.parse::<Ulid>().ok());
        let is_over = id.is_some_and(|id| {
            !waiting.contains(&id) && i128::from(id.timestamp_ms()) < i128::from(oldest.as_millisecond())
        });
        if is_over {
            delete_folder(&folder).await;
        }
    }

    Ok(())
}

impl Changes<SentImage> {
    /// Refuse what makes no sense whatever the collection holds.
    fn check_shape(&self) -> laravel::Result<()> {
        let count = self.entities.len() + self.items.len() + self.edits.len();
        if count == 0 {
            return Err(Refused::new("There is nothing to change.").into());
        }
        if count > MOST_CHANGES {
            return Err(Refused::new(format!(
                "A review holds {MOST_CHANGES} changes at most, and this one has {count}. Prepare several, one after \
                 the other."
            ))
            .into());
        }

        let mut references = HashSet::new();
        for reference in self.entities.iter().filter_map(|entity| entity.reference.as_deref()) {
            if reference.trim().is_empty() || reference.parse::<Ulid>().is_ok() || !references.insert(reference) {
                return Err(Refused::new(format!(
                    "The `ref` \"{reference}\" can't be used: each must be a different text, and not an id."
                ))
                .into());
            }
        }
        let mut edited = HashSet::new();
        if let Some(edit) = self.edits.iter().find(|edit| !edited.insert(edit.id)) {
            return Err(Refused::new(format!("The item {} is edited twice.", edit.id)).into());
        }

        Ok(())
    }

    /// The changes with the names of the files that their images will have, and these images.
    fn set_images_aside(self) -> (Changes<Waiting>, Vec<(String, SentImage)>) {
        let mut images = Vec::new();
        let mut set_aside = |image: Option<SentImage>, name: String| {
            image.map(|image| {
                images.push((name.clone(), image));
                Waiting(name)
            })
        };
        let changes = Changes {
            entities: self.entities,
            items: self
                .items
                .into_iter()
                .enumerate()
                .map(|(index, item)| NewItem {
                    image: set_aside(item.image, format!("items-{index}")),
                    item_type: item.item_type,
                    values: item.values,
                })
                .collect(),
            edits: self
                .edits
                .into_iter()
                .enumerate()
                .map(|(index, edit)| ItemEdit {
                    image: set_aside(edit.image, format!("edits-{index}")),
                    id: edit.id,
                    values: edit.values,
                })
                .collect(),
        };

        (changes, images)
    }
}

/// Changes ready to be written, with all that they depend on locked until the end of the transaction.
struct Plan<'a> {
    changes: &'a Changes<Waiting>,
    catalog: Catalog,
    /// The items to edit, as they are.
    items: HashMap<Ulid, Item>,
    versions: BTreeMap<String, String>,
}

impl<'a> Plan<'a> {
    /// The locks are in the order of every other save: the item types, the entity types, the links of the user's items,
    /// then the items, with those they're linked to.
    async fn open(user: &User, changes: &'a Changes<Waiting>) -> laravel::Result<Self> {
        ItemType::query().order_by(ItemType::id).shared_lock().get().await?;
        if changes.entities.is_empty() {
            EntityType::hold_all().await?;
        } else {
            EntityType::lock_all().await?;
        }
        let ids = changes.edits.iter().map(|edit| edit.id).collect();
        let items = item_links::hold_items(user.id, &ids).await?;
        let catalog = Catalog::load().await?;

        let mut versions = BTreeMap::new();
        for entity in &changes.entities {
            if let Some(entity_type) = catalog.entity_type(&entity.entity_type) {
                let version = version(entity_type.updated_at, &entity_type.properties, |property| {
                    property.updated_at
                });
                versions.insert(entity_type.id.to_string(), version);
            }
        }
        let added = changes
            .items
            .iter()
            .filter_map(|item| catalog.item_type(&item.item_type));
        let edited = items.values().filter_map(|item| catalog.type_of(item).ok());
        for item_type in added.chain(edited) {
            let version = version(item_type.updated_at, &item_type.properties, |property| {
                property.updated_at
            });
            versions.insert(item_type.id.to_string(), version);
        }
        for item in items.values() {
            versions.insert(item.id.to_string(), item.updated_at.to_string());
        }

        Ok(Self {
            changes,
            catalog,
            items,
            versions,
        })
    }

    /// Make every change, with the images waiting in `folder`, or without any while only trying. Everything refused is
    /// told at once.
    async fn write(&self, user: &User, folder: Option<&str>) -> laravel::Result<Written> {
        let mut problems = Vec::new();
        let mut references = HashMap::new();
        let mut written = Written {
            entities: Vec::new(),
            items: Vec::new(),
            edits: Vec::new(),
        };

        for (index, new) in self.changes.entities.iter().enumerate() {
            let Some(entity_type) = self.catalog.entity_type(&new.entity_type) else {
                problems.push(format!("entities[{index}]: no entity type is `{}`.", new.entity_type));
                continue;
            };
            let sent = match by_id(&entity_type.properties, &new.values, &references) {
                Ok(fields) => SentValues::from(fields),
                Err(unknown) => {
                    problems.extend(unknown.iter().map(|problem| format!("entities[{index}]: {problem}")));
                    continue;
                }
            };
            match entities::create(entity_type.id, sent, ImageChange::Keep, None, new.allow_same_title).await {
                Ok(entity) => {
                    if let Some(reference) = &new.reference {
                        references.insert(reference.clone(), entity.id);
                    }
                    written.entities.push(entity);
                }
                Err(error) => {
                    let invalid = invalid(error)?;
                    let explained = match invalid.errors().get("duplicate").and_then(|titles| titles.first()) {
                        Some(title) => vec![same_title(entity_type, title, &written.entities).await?],
                        None => explained(&invalid, &entity_type.properties),
                    };
                    problems.extend(explained.iter().map(|problem| format!("entities[{index}]: {problem}")));
                }
            }
        }

        for (index, new) in self.changes.items.iter().enumerate() {
            let Some(item_type) = self.catalog.item_type(&new.item_type) else {
                problems.push(format!("items[{index}]: no item type is `{}`.", new.item_type));
                continue;
            };
            let sent = match by_id(&item_type.properties, &new.values, &references) {
                Ok(fields) => SentValues::from(fields),
                Err(unknown) => {
                    problems.extend(unknown.iter().map(|problem| format!("items[{index}]: {problem}")));
                    continue;
                }
            };
            let image = waiting_image(folder, new.image.as_ref()).await?;
            match items::create(user, item_type.id, sent, image, None).await {
                Ok(item) => written.items.push(item),
                Err(error) => {
                    let explained = explained(&invalid(error)?, &item_type.properties);
                    problems.extend(explained.iter().map(|problem| format!("items[{index}]: {problem}")));
                }
            }
        }

        for (index, edit) in self.changes.edits.iter().enumerate() {
            let Some(before) = self.items.get(&edit.id) else {
                problems.push(format!("edits[{index}]: no item of the user has the id {}.", edit.id));
                continue;
            };
            let properties = &self.catalog.type_of(before)?.properties;
            let sent = match by_id(properties, &edit.values, &references) {
                Ok(named) => merged(properties, before, named),
                Err(unknown) => {
                    problems.extend(unknown.iter().map(|problem| format!("edits[{index}]: {problem}")));
                    continue;
                }
            };
            let image = waiting_image(folder, edit.image.as_ref()).await?;
            let mut after = before.clone();
            match items::update(&mut after, sent, image).await {
                Ok(()) if edit.image.is_none() && after.values.0 == as_stored_now(properties, &before.values) => {
                    problems.push(format!("edits[{index}]: it changes nothing."));
                }
                Ok(()) => written.edits.push((before.clone(), after)),
                Err(error) => {
                    let explained = explained(&invalid(error)?, properties);
                    problems.extend(explained.iter().map(|problem| format!("edits[{index}]: {problem}")));
                }
            }
        }

        if problems.is_empty() {
            Ok(written)
        } else {
            Err(Refused::because(&problems).into())
        }
    }

    /// The review of what [`Plan::write`] made.
    async fn text(&self, written: &Written) -> laravel::Result<String> {
        let added: Vec<bool> = self.changes.items.iter().map(|item| item.image.is_some()).collect();
        let edited: Vec<bool> = self.changes.edits.iter().map(|edit| edit.image.is_some()).collect();

        review::text(&self.catalog, written, &added, &edited).await
    }
}

fn changed_since() -> Refused {
    Refused::new(
        "Nothing was saved: something in this review changed since. Prepare the changes again and show the user the \
         new review.",
    )
}

/// What tells whether a type changed: its properties change without it.
fn version<P: TypeProperty>(updated_at: Timestamp, properties: &[P], of: impl Fn(&P) -> Timestamp) -> String {
    let mut version = updated_at.to_string();
    for property in properties {
        version.push_str(&format!(" {}@{}", property.id(), of(property)));
    }

    version
}

/// The values an assistant names by the slug of their property, by its id as a form sends them, with the ids of the
/// entities that the review adds. Fails with what names no property.
fn by_id(
    properties: &[impl TypeProperty],
    values: &Map<String, Value>,
    references: &HashMap<String, Ulid>,
) -> Result<HashMap<String, Value>, Vec<String>> {
    let mut fields = HashMap::new();
    let mut unknown = Vec::new();
    for (slug, value) in values {
        match properties.iter().find(|property| property.slug() == slug) {
            // Its images are sent one by one from the form, before the save.
            Some(property) if property.kind() == PropertyKind::Gallery => unknown.push(format!(
                "`{slug}` is a gallery: only the user can change its images, in Omnia."
            )),
            // The review doesn't show them.
            Some(property) if property.kind() == PropertyKind::Item => unknown.push(format!(
                "`{slug}` links to other items: only the user can change it, in Omnia."
            )),
            Some(property) => {
                let value = if property.kind() == PropertyKind::Entity {
                    links(value, references)
                } else {
                    value.clone()
                };
                fields.insert(property.id().to_string(), value);
            }
            None => unknown.push(format!("no property is `{slug}`: `list_types` has them.")),
        }
    }

    if unknown.is_empty() { Ok(fields) } else { Err(unknown) }
}

/// The links of an entity property as a form sends them. An assistant can also give a single one, the reference of an
/// entity of the review in place of an id, or a link as `read_item` shows it.
fn links(value: &Value, references: &HashMap<String, Ulid>) -> Value {
    let id = |value: &Value| {
        let named = value.get("entity").unwrap_or(value);

        named
            .as_str()
            .and_then(|text| references.get(text))
            .map_or_else(|| named.clone(), |id| id.to_string().into())
    };
    let link = |row: &Value| match row.get("value") {
        Some(associated) => serde_json::json!({ "entity": id(row), "value": id(associated) }),
        None => id(row),
    };

    match value {
        Value::Null => Value::Null,
        Value::Array(rows) => rows.iter().map(link).collect(),
        single => Value::Array(vec![link(single)]),
    }
}

/// The values of the item with the `named` ones in their place, as its form would send them: the others stay, even one
/// that its user accepted in another format than its property's.
fn merged(properties: &[impl TypeProperty], item: &Item, named: HashMap<String, Value>) -> SentValues {
    let mut accepted = HashSet::new();
    let mut fields = HashMap::new();
    for (id, value) in as_stored_now(properties, &item.values) {
        let id = id.to_string();
        if named.contains_key(&id) {
            continue;
        }
        let rows = value.as_array().map_or(0, Vec::len);
        accepted.extend((0..rows).map(|row| format!("{id}.{row}")));
        accepted.insert(id.clone());
        // A form names the images of a gallery by their ids.
        let images = gallery_of(&value);
        let value = if images.is_empty() {
            value
        } else {
            images.iter().map(|image| image.id.to_string()).collect()
        };
        fields.insert(id, value);
    }
    fields.extend(named);

    SentValues {
        fields,
        accepted,
        ..SentValues::default()
    }
}

/// The error of the forms in `error`, or `error` itself when it's another one.
fn invalid(error: laravel::Error) -> laravel::Result<InvalidInput> {
    match error.downcast_ref::<InvalidInput>() {
        Some(invalid) => Ok(invalid.clone()),
        None => Err(error),
    }
}

/// Tells the assistant which entity has the title already.
async fn same_title(entity_type: &EntityType, title: &str, added: &[Entity]) -> laravel::Result<String> {
    let existing = Entity::query()
        .filter(Entity::entity_type_id.eq(entity_type.id))
        .filter(Entity::title.eq(title))
        .order_by(Entity::id)
        .first()
        .await?;
    let place = match &existing {
        Some(existing) if added.iter().any(|entity| entity.id == existing.id) => "in this review".to_owned(),
        Some(existing) => format!("with the id {}", existing.id),
        None => "already".to_owned(),
    };

    Ok(format!(
        "`{}` has an entity titled \"{title}\" {place}. Link to that one, or, only if the user wants another one with \
         the same title, set `allow_same_title`.",
        entity_type.slug
    ))
}

async fn waiting_image(folder: Option<&str>, image: Option<&Waiting>) -> laravel::Result<ImageChange> {
    Ok(match (folder, image) {
        (Some(folder), Some(Waiting(name))) => {
            ImageChange::Replace(storage::get(&format!("{folder}/{name}")).await?.into())
        }
        _ => ImageChange::Keep,
    })
}

/// Download or read each image, check it as a form does, and write it to `folder` until its review is confirmed.
async fn keep_images(folder: &str, images: Vec<(String, SentImage)>) -> laravel::Result<()> {
    // Not an `async |…|` closure: in a stream, it crashes incremental builds of rustc 1.100 after some merges.
    let mut received = stream::iter(images)
        .map(|(name, image)| async move { (name, receive(image).await) })
        .buffered(DOWNLOADS_AT_ONCE);
    let mut problems = Vec::new();

    // Checked one at a time: a decoded image can fill hundreds of megabytes.
    while let Some((name, contents)) = received.next().await {
        let checked = match contents {
            Ok(contents) => match images::check(contents).await {
                Ok(contents) => Ok(contents),
                Err(error) => {
                    let invalid = invalid(error)?;
                    let message = invalid.errors().values().flatten().next();
                    Err(message.map(|message| sentence(message)).unwrap_or_default())
                }
            },
            Err(problem) => Err(problem),
        };
        match checked {
            Ok(contents) => storage::put(&format!("{folder}/{name}"), contents).await?,
            Err(problem) => {
                let (list, index) = name.split_once('-').unwrap_or((&name, ""));
                problems.push(format!("{list}[{index}]: Image: {problem}"));
            }
        }
    }

    if problems.is_empty() {
        Ok(())
    } else {
        Err(Refused::because(&problems).into())
    }
}

async fn receive(image: SentImage) -> Result<Vec<u8>, String> {
    match image {
        SentImage::Url(address) => downloads::get(&address, images::MAX_BYTES)
            .await
            .map_err(|refused| format!("{refused}.")),
        SentImage::Data(data) => {
            let contents = BASE64_STANDARD
                .decode(data.trim())
                .map_err(|_| "its `data` isn't Base64.".to_owned())?;
            if contents.len() > LARGEST_FILE {
                return Err("a file is over 8 MB: give its web address instead.".into());
            }

            Ok(contents)
        }
    }
}

fn folder(review: Ulid) -> String {
    format!("{FOLDER}/{review}")
}

/// A failure is only logged: `prune` tries again.
async fn delete_folder(folder: &str) {
    if let Err(error) = storage::delete_directory(folder).await {
        tracing::error!(%error, folder, "The images of an assistant's review couldn't be deleted");
    }
}
