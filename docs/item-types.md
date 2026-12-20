# Item types

An item type is a kind of item an administrator defines, like books, DVDs, vinyls or figurines: its names, and the
properties every item of that type will have. Items themselves are not built yet.

## Data

`item_types` (`app::models::ItemType`):

| Column | What |
| --- | --- |
| `id` | A ULID (`laravel::str::Ulid`), generated on creation, so ids in URLs don't count the types |
| `singular`, `plural` | The names, in French or English whatever the application's language |
| `gender` | `masculine` or `feminine` (`Gender`), so French text can say « Nouvelle figurine » or « Nouveau livre » |
| `slug` | Required and unique |
| `position` | The order of the list. A new type goes at the end |

`item_type_properties` (`app::models::ItemTypeProperty`), deleted with their type, one by one so that the
[activity log](activity-log.md) records each (`actions::item_types::delete`):

| Column | What |
| --- | --- |
| `id`, `item_type_id` | ULIDs, like the type's |
| `label` | The name of the field |
| `slug` | Required, and unique within its type |
| `kind` | `text`, `long_text`, `number` or `boolean` (`PropertyKind`) |
| `required` | Whether every item must fill it |
| `position` | The order of the properties within their type |

A slug is lowercase letters and digits, in words joined by single hyphens (the `Slug` rule, `errors.slug_format`).
The form suggests it from the plural or the label, and the server only checks it: an empty slug is refused
(`errors.required`), never generated. Renaming a type or a property keeps its slug, and only the administrator changes
it.

[`spatie-laravel-sluggable`](https://spatie.be/docs/laravel-sluggable-rust) is installed, its provider registered in
`src/app.rs`, but no model uses it yet.

## The page

`/item-types` (`item_types::index`) is for users with the `manage item types` [permission](permissions.md)
(`ItemTypePolicy::manage`); others get a `403`. The **Item types** link shows in the header only for them.

Each type is a card with its plural name and its number of properties, dragged by its grip to reorder once there are at
least two. Its buttons edit the definition, edit the properties, or delete the type after a confirmation. A last box,
**New item type**, adds one; with no type yet, an empty state invites to create the first one.

| Action | Route | Handler |
| --- | --- | --- |
| Create a type and its properties | `POST /item-types` | `item_types::store` |
| Rename a type | `PUT /item-types/{item_type}` | `item_types::update` |
| Replace its properties | `PUT /item-types/{item_type}/properties` | `item_type_properties::update` |
| Delete it | `DELETE /item-types/{item_type}` | `item_types::destroy` |
| Reorder the types | `PUT /item-types/order` | `item_type_order::update` |

Each change shows a toast, except reordering: the cards move at once, before the server answers. Every change is in the
[activity log](activity-log.md).

## Creating a type

**New item type** opens a dialog in two [steps](design.md#dialogs-in-steps):

1. **Definition**: singular, plural, gender and slug. The fields have no placeholders. The plural is suggested from
   the singular, and the slug follows the plural, until the administrator edits them. The gender's help adds a French
   example built from the singular, like « Nouveau livre », once the singular is filled in. The button to the next
   step checks these fields on the server with
   [Precognition](https://laravel.com/rust/docs/0.x/validation#precognition) (`POST /item-types` is
   `precognitive()`), so a taken slug shows before the second step.
2. **Properties**: at least one (`errors.properties_required`). Each property opens in a second dialog over the first,
   and the list reorders by dragging.

**Create** sends the whole type in one request, saved in one transaction (`item_types::create`, in
`src/actions/item_types.rs`).

The plural suggestions come from `resources/js/lib/plural.ts`: French rules and the `pluralize` package for English.
When the two disagree, both are offered, the application's language first.

## Editing a type

Each step opens alone. Saving the properties sends the whole list in its order, saved in one transaction
(`item_types::replace_properties`): a property with an `id` is updated, one without is added, and the ones left out are
deleted, one by one so that the [activity log](activity-log.md) records each. An `id` from another type is refused, and
so are two properties with the same slug. Properties can swap their slugs in one save: the unique constraint on
`(item_type_id, slug)` is `DEFERRABLE INITIALLY DEFERRED`, so PostgreSQL checks it at commit.
