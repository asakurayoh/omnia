# Entities

An entity is one of the people, companies or places that items refer to, like the author Frank Herbert: a value for
some of the properties of its [entity type](entity-types.md). Unlike [items](items.md), entities belong to nobody: every
signed-in user sees the same ones, adds some and edits any of them on their type's page, `/entities/{slug}`. Only users
with the `manage entity types` [permission](permissions.md) delete them.

Items don't link to entities yet.

## Data

`entities` (`app::models::Entity`, in `src/models/entity.rs` with `EntityFactory` and `EntityPolicy`):

| Column | What |
| --- | --- |
| `id` | A ULID |
| `entity_type_id` | Its type, which never changes. Cascades on delete: deleting a type deletes its entities |
| `values` | JSONB, required: the values, keyed by property id, in the [shape of an item's](items.md#data) |
| `title` | The title its type's header gives it, `NULL` when no template is usable (see [the title](#the-title)). Not sent to the page |
| `created_at`, `updated_at` | Timestamps |

There is no owner: deleting a user deletes no entity, and the [activity log](#activity-log) says who did what.

## Routes

| Action | Route | Handler |
| --- | --- | --- |
| The page of a type | `GET /entities/{entity_type:slug}` | `entities::index` |
| Add an entity | `POST /entities` | `entities::store` |
| Replace its values | `PUT /entities/{entity}` | `entities::update` |
| Delete it | `DELETE /entities/{entity}` | `entities::destroy` |

- **The page** renders `Entities/Index` with `entityType`, the type with its properties, and `entities`, a paginator of
  30 (`Entity::of`). An unknown slug answers `404`; a `?page=` past the last one redirects to the last one.
- **Adding** takes `entity_type_id` and `values`, and redirects to the page of the list that holds the new entity
  (`Entity::page`). An unknown type is refused on `entity_type_id` (`errors.invalid`).
- **Editing** takes `values` only, and replaces them all.
- **Editing and deleting** redirect back to the page they came from, which leads to the last one if it's gone.
- **Deleting** without `manage entity types` answers `403` (`EntityPolicy::delete`).

The values are checked like an item's, by the same `resolve_values`: see [validation](items.md#validation). Adding and
editing also ask about [duplicates](#duplicates). The writes go through `src/actions/entities.rs`.

## The title

Everywhere, the page renders titles and subtitles itself, with `renderHeader` (see
[rendering](item-types.md#rendering)). The server also needs the title, to sort the list before it cuts it into pages
and to find duplicates, so `Header::title` (`src/models/header.rs`) renders it too and `entities.title` stores it, up to
500 characters.

The rules exist twice, so both versions run the same cases, in `tests/fixtures/header-titles.json`: `renderHeader` in
`resources/js/lib/item-header.test.ts`, `Header::title` in `tests/header_titles.rs`. Add a case there when a rule
changes.

- **It's computed** when an entity is saved, and again for all the type's entities when its header changes, from
  **Header** or from **Properties** (`Entity::refresh_titles`), in the same transaction. To keep a title from the old
  header out, saving an entity takes a shared lock on its type's row, which a change of the header or the properties
  locks for itself.
- **It sorts** the list, untitled entities last, then by `id`. The column's collation, `und-x-icu`, puts accents and
  case where a reader expects them: “Émile Zola” comes before “Frank Herbert”. An index on
  `(entity_type_id, title, id)` serves the list.

## Duplicates

Two people can share a name, so a title that another entity of the same type already has is never forbidden, only
confirmed:

1. `POST` or `PUT` saves nothing and answers a validation error on `duplicate`. Its message is the title of the existing
   entity, not a translation key.
2. The page opens a dialog over the form, `DuplicateDialog` (`resources/js/components/entities/duplicate-dialog.tsx`):
   “Frank Herbert already exists”. **Cancel** goes back to the form as it was.
3. **Add anyway**, or **Save anyway**, sends the same request with `accept_duplicate: true`, which skips the check.

Case, accents and extra spaces don't count: “emile  zola” is a duplicate of “Émile Zola”. `Entity::same_title` compares
with `ignore_case_accents`, an ICU collation that the migration of the table creates. The subtitle doesn't count, an
untitled entity is never a duplicate, and editing asks only when the title changes.

## The page

`resources/js/pages/Entities/Index.tsx` shows a [table with actions on its rows](design.md#tables), one row per entity:
its title and subtitle (`CardHeading`), then **Edit** and, with `manage entity types`, the delete button. The other
properties are only in the form. The type's [card layout](entity-types.md#card-layout) isn't used there.

The form is the item form, `ValuesDialog` (`resources/js/components/values-dialog.tsx`), whose `family` says where it
is sent. The page shows the toasts itself, like [**My collection**](items.md#the-page).

The **Entities** menu of the header lists the types in the administrators' order, and leads to their pages. It takes
them from `entityMenu`, a [shared prop](authentication.md#shared-props), and doesn't show without any type (see the
[header's rules](design.md#the-header)).

## Activity log

Entities have their own log, `entities` (`LogName::Entities`), with the events and properties of the
[items' log](items.md#activity-log): `entity_type_id`, `singular`, `gender` and `labels`. The title isn't in it: a
change of the type's header, which gives the entities new titles, is an entry of the type, not one per entity.

## What entity types do with entities

As for [item types](items.md#what-item-types-do-with-items), deleting a type deletes its entities, after a confirmation
that counts them, and a property that entities have a value for can't be deleted nor change kind. `GET /entity-types`
sends each type's `entities_count`, and `propertyEntityCounts` (`Entity::counts_by_property`).
