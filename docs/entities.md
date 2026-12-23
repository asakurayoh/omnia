# Entities

An entity is one of the people, companies or places that items refer to, like the author Frank Herbert: a value for
some of the properties of its [entity type](entity-types.md). Unlike [items](items.md), entities belong to nobody: every
signed-in user sees the same ones, adds some and edits any of them on their type's page, `/entities/{slug}`. Only users
with the `manage entity types` [permission](permissions.md) delete them.

Items link to entities through the properties of their type, and so do entities, like a publisher to its country: see
[links to entities](items.md#links-to-entities).

## Data

`entities` (`app::models::Entity`, in `src/models/entity.rs` with `EntityFactory` and `EntityPolicy`):

| Column | What |
| --- | --- |
| `id` | A ULID |
| `entity_type_id` | Its type, which never changes. Cascades on delete: deleting a type deletes its entities |
| `values` | JSONB, required: the values, keyed by property id, in the [shape of an item's](items.md#data). A GIN index finds the entities that link to another |
| `title` | The title its type's header gives it, `NULL` when no template is usable (see [the title](#the-title)). Not sent to the page |
| `image` | JSONB, nullable: its [image](images.md#data), whose files are on the disk. Only when its type [allows one](entity-types.md#allowing-an-image) |
| `created_at`, `updated_at` | Timestamps |

There is no owner: deleting a user deletes no entity, and the [activity log](#activity-log) says who did what.

## Routes

| Action | Route | Handler |
| --- | --- | --- |
| The page that lists the types | `GET /entities` | `entity_lists::index` |
| The page of a type | `GET /entities/{entity_type:slug}` | `entities::index` |
| The entities to choose from in a form | `GET /entities/{entity_type:slug}/options` | `entity_options::index` |
| Add an entity | `POST /entities` | `entities::store` |
| Replace its values, and its image if asked | `PUT /entities/{entity}` | `entities::update` |
| Delete it | `DELETE /entities/{entity}` | `entities::destroy` |
| Show its history | `GET /entities/{entity}/history` | `entity_histories::show` (see [history](#history)) |
| Show its image, reduced | `GET /entities/{entity}/images/{image}/{width}` | `entity_images::show` (see [images](images.md#showing)) |

- **The list of the types** renders `EntityLists/Index`, for every signed-in user, with `entityTypes`: the types in the
  administrators' order, without their properties, each with its `entities_count` (`load_count(EntityType::entities)`,
  one query for all the types).
- **The page of a type** renders `Entities/Index` with `entityType`, the type with its properties, and `entities`, a
  paginator of 30 (`Entity::of`), with only those that match the [filters](items.md#filters) of the address, also sent
  as `filters`. `linkedEntities` has those they [link to](items.md#links-to-entities), by id, in one query for the page
  (`Entity::linked_to_entities`), and `entityTypes` every type, for the forms opened from the form. An unknown slug
  answers `404`; a `?page=` past the last one redirects to the last one.
- **The counts of the page** are by entity id, and leave out the entities whose count is 0:

  | Prop | Counts | For |
  | --- | --- | --- |
  | `ownItemCounts` | The user's own items that use each entity (`Item::counts_by_entity`, with an owner) | Everyone |
  | `itemCounts` | Everyone's items that do (the same, without an owner) | `manage entity types`; empty for the others |
  | `entityCounts` | The other entities that do, then by type id (`Entity::counts_by_entity`) | `manage entity types`; empty for the others |

- **The options** answer JSON, for every signed-in user, `entities` with their `linkedEntities`, for their subtitles.
  They are the first 20 by title, or the first 20 whose title contains `?search=`, ignoring case and accents
  (`Entity::options`), and the hyphens when it's a number, so that the digits of an ISBN find it, without those whose
  ids are in `?except[]=`. Its `LIKE` with `ignore_case_accents` needs PostgreSQL 18.
- **Adding** takes `entity_type_id` and `values`, and redirects to the page of the list that holds the new entity
  (`Entity::page`), without the filters. An unknown type is refused on `entity_type_id` (`errors.invalid`). A request
  that asks for JSON, as the **+** of a form does, gets the entity instead of the redirect.
- **Editing** takes `values`, and replaces them all.
- **Both** also take `accept_format`, the values to [save despite their format](items.md#saving-despite-the-format), and
  `image`, a file, and editing takes `remove_image` (see [saving an image](images.md#saving)). A file for a type that
  doesn't [allow an image](entity-types.md#allowing-an-image) is `errors.invalid` on `image`.
- **Adding** also takes `copy_image_from`, for [a copy](items.md#copying-an-item). When the type doesn't allow an image,
  it is ignored: the copy has none.
- **Editing and deleting** redirect back to the page they came from, filters included, which leads to the last one if
  it's gone.
- **Deleting** without `manage entity types` answers `403` (`EntityPolicy::delete`), and an entity in use is
  [refused](#deleting-an-entity).

The values are checked like an item's, by the same `resolve_values`: see [validation](items.md#validation). Adding and
editing also ask about [duplicates](#duplicates). The writes go through `src/actions/entities.rs`.

## The title

Everywhere, the page renders titles and subtitles itself, with `renderHeader` (see
[rendering](item-types.md#rendering)). The server also needs the title, to sort the list before it cuts it into pages
and to find duplicates, so `Header::title` (`src/models/header.rs`) renders it too and `entities.title` stores it, up to
500 characters. `EntityType::title_of` gives it the texts in the [format](item-types.md#formats) of their property.

The rules exist twice, so both versions run the same cases, in `tests/fixtures/header-titles.json`: `renderHeader` in
`resources/js/lib/item-header.test.ts`, `Header::title` in `tests/header_titles.rs`. Add a case there when a rule
changes.

- **The title of an entity is computed** when the entity is saved, and again for all the type's entities when its header
  changes, from **Header** or from **Properties**, or the [format](item-types.md#formats) of a property does
  (`Titles::refresh_types`), in the same transaction. A new [table of ISBNs](item-types.md#updating-the-table) does the
  same for the types whose title shows an ISBN, their own or that of an entity they link to. To keep a title from the
  old header out, saving an entity shares the [locks on the entity types](entity-types.md#locks), which a change of a
  header or of properties takes for itself.
- **It sorts** the list, untitled entities last, then by `id`. The column's collation, `und-x-icu`, puts accents and
  case where a reader expects them: “Émile Zola” comes before “Frank Herbert”. An index on `(entity_type_id, title, id)`
  serves the list.

Items keep no copy of what they show of an entity. Their page reads it each time (see [the items'
routes](items.md#routes)), so editing an author's nationality changes the card of every book that shows it. The same
goes for the subtitle and the card of an entity.

### Titles made of other entities

When the header of a type has a property that [links to entities](entity-types.md#properties-that-link-to-entities) in a
title, the stored title depends on other entities: their titles, or the [fields](item-types.md#fields-of-an-entity)
chosen. `Titles` (`src/models/titles.rs`) keeps them in step. It sorts the types, each after those its title shows,
which is always possible since [titles never loop](entity-types.md#properties-that-link-to-entities).

- **Editing an entity gives their new title to those that show it,** in the same transaction, then to those that show
  these, until none changes (`refresh_showing`). A change of a type's header or format does the same
  (`refresh_types`). `lock_showing` finds the entities of each type in one query, and only the titles that changed are
  written.
- **These other titles make no entry in the activity log and no question about [duplicates](#duplicates).** The entry of
  the entity that changed says it all.
- **An untitled entity leaves no text in the title,** nor its affixes: “Untitled country” depends on the reader's
  language, so only the page can say it. When nothing else is in the title, it's `NULL`, and the entity sorts with the
  untitled ones. It gets its title as soon as the other one does. In the page, `renderHeader` shows “Untitled country”
  in its place.
- **Saving an entity locks its rows in this order,** after the types: the entities that its title shows
  (`hold_shown`, `FOR SHARE`, type by type in the sorted order), itself (`Entity::lock`), or the one whose image a new
  one [copies](images.md#saving) (`image_to_copy`, `FOR SHARE`), the others that it links to (`Entity::hold`), then
  those whose title shows it. Whoever renames a country waits for the publishers being saved with
  it, then sees them; whoever saves a publisher waits for the country's new name.

## Duplicates

Two people can share a name, so a title that another entity of the same type already has is never forbidden, only
confirmed:

1. `POST` or `PUT` saves nothing and answers a validation error on `duplicate`. Its message is the title of the existing
   entity, not a translation key.
2. The page opens a dialog over the form, `DuplicateDialog` (`resources/js/components/entities/duplicate-dialog.tsx`):
   “Frank Herbert already exists”. **Cancel** goes back to the form as it was.
3. **Add anyway**, or **Save anyway**, sends the same request, its image included, with `accept_duplicate: true`, which
   skips the check. The refused one made no file.

Case, accents and extra spaces don't count: “emile  zola” is a duplicate of “Émile Zola”. `Entity::same_title` compares
with `ignore_case_accents`, an ICU collation that the migration of the table creates. The subtitle doesn't count, an
untitled entity is never a duplicate, and editing asks only when the title changes. [A copy](items.md#copying-an-item)
whose title is left as it was therefore asks.

## Deleting an entity

An entity that an item of any user or another entity links to, or has as the [value of a
link](items.md#the-value-of-a-link), can't be deleted: `actions::entities::delete` refuses it on `entity`
(`errors.entity_in_use`), in a transaction that [keeps links whole](items.md#no-broken-links). An entity that only links
to itself can be. The page refuses it first, from `itemCounts` and `entityCounts`, in a [refusal
dialog](design.md#feedback): “United States can’t be deleted”, then “1 item uses it, in all collections. 2 publishers
use it.”, with a sentence for the items and one for each entity type. The number of items counts everyone's, unlike the
list's [**Items** column](#the-page-of-a-type), which can say 0 for the same entity; the dialog doesn't say whose they are. When
the server refuses all the same, because something got the entity since the page loaded, the dialog gives its message.

## The list of the types

`resources/js/pages/EntityLists/Index.tsx` shows one card per type, a link to the type's page: its initial on the same
color as on the **Entity types** page (`TypeInitial`), its plural name, and how many entities it has, which are
everyone's. `countText` (`resources/js/components/items/item-title.tsx`) words the number with the type's own names:
French counts 0 in the singular (« 0 auteur »), English in the plural (“0 authors”). A long name wraps rather than widen
the page.

The header's **Entities** link leads there. It comes from `mainLinks` and is marked as current on the page of a type
too, which has no link back. Without any type, the link doesn't show (`hasEntityTypes`, a [shared
prop](authentication.md#shared-props)); the address still works, with an empty state that links to **Entity types** for
those who can manage them.

## The page of a type

`resources/js/pages/Entities/Index.tsx` shows a [table with actions on its rows](design.md#tables), one row per entity:
its title and subtitle (`CardHeading`), how many of the user's own items use it, then `EntityActions`: **Edit**,
**Copy**, **History** and, with `manage entity types`, the delete button; on a phone, a pencil and a menu with the
others. The number, `OwnItemCount` (`resources/js/components/entities/own-item-count.tsx`), links to [those
items](items.md#the-items-of-an-entity); a 0 is muted, and isn't a link. The other properties and the [image](images.md)
are only in the form. The type's [card layout](entity-types.md#card-layout) isn't used there. The page has the same
[filters](items.md#the-filters-on-the-page) as an item type's, for the [filterable](item-types.md#filterable) properties
of the entity type.

The form is the item form, `ValuesDialog` (`resources/js/components/values-dialog.tsx`), whose `family` says where it is
sent, with the same [field for the entities](items.md#the-field) it links to. It has an image field when the type
[allows an image](entity-types.md#allowing-an-image); without one, the labels sit at the left of the fields. The page
shows the toasts itself, like [**My collection**](items.md#the-page).

## Activity log

Entities have their own log, `entities` (`LogName::Entities`), with the events and properties of the [items'
log](items.md#activity-log): `title`, `entity_type_id`, `singular`, `gender`, `labels`, `image`, `link_values` and
`entities`, the titles of the entities it links to. A change of the type's header, or of an entity [that the title
shows](#titles-made-of-other-entities), is one entry, not one for each title that follows.

## History

Every signed-in user opens the changes of an entity from its row, since everyone may edit it. Only those with the
`view activity log` permission see, and receive, who made each one: see [the history of an item or an
entity](activity-log.md#the-history-of-an-item-or-an-entity). The changes are [kept as long as the
entity](activity-log.md#retention).

## What entity types do with entities

As for [item types](items.md#what-item-types-do-with-items), deleting a type deletes its entities, after a confirmation
that counts them, unless a property of another type [links to it or uses it as a
value](entity-types.md#deleting-a-type), and a property that entities have a value for can't be deleted nor change kind
or entity type. `GET /entity-types` sends the numbers that the messages need (see [its props](entity-types.md#routes)).
Deleting an entity or its type also deletes the files of the images (see [images](images.md#deleting)).
