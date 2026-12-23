# Entity types

An entity type is a kind of entity an administrator defines, the people, companies or places that items refer to, like
authors or publishers. It has the names, properties and header of an [item type](item-types.md), and its card layout is
a [single list](#card-layout). This page gives what is its own; the shared rules are in [Item types](item-types.md).

What users add to a type, on its own page, is in [Entities](entities.md).

## Data

`entity_types` (`app::models::EntityType`) has the [columns of `item_types`](item-types.md#data), but its `layout` is a
[list](#card-layout), and it has one more, `allows_image`, `false` by default (see [allowing an
image](#allowing-an-image)). Its `slug` is unique among entity types only, so an item type may have the same one.

`entity_type_properties` (`app::models::EntityTypeProperty`) has the columns of `item_type_properties`, with
`entity_type_id` instead of `item_type_id`, and the same deferrable unique constraint, on `(entity_type_id, slug)`. It
has neither the columns nor the kind of the [properties that link to
entities](item-types.md#properties-that-link-to-entities): `EntityType::save_properties` refuses the `entity` kind
(`errors.invalid` on `properties.{i}.kind`). It refuses `shared_property_id` and `share` too: only item types [share
properties](item-types.md#shared-properties).

The tables are separate from the item types' because the two will grow apart. What doesn't depend on the table is
shared:

| Module | What both kinds of types use |
| --- | --- |
| `src/models/property.rs` | `PropertyKind`, `PropertyFields`, the `Slug` rule, and `PropertyChanges::between`, which compares the properties of a type with the ones a form sends and refuses duplicate slugs, foreign ids and rules that make no sense |
| `src/models/rules.rs` | `PropertyRules`, the [rules](item-types.md#rules) of a property, and `TextFormat`, its formats |
| `src/models/entity_field.rs` | `EntityField` and `FieldChoices`: the [fields of an entity](item-types.md#fields-of-an-entity) that an item type shows, and `LinkedEntity`, the entity it takes them from |
| `src/models/header.rs` | `Header` and `HeaderFields`: the [header](item-types.md#header), with the [display](item-types.md#rendering) of each property, and its validation |
| `src/models/values.rs` | `resolve_values`, which checks the values of an [item](items.md#validation) or an [entity](entities.md) against the properties of its type |
| `src/models/layout.rs` | The check of placed properties, behind `ItemTypeLayout` and `EntityTypeLayout`, and of the [fields of an entity](item-types.md#fields-of-an-entity) on an item's card |

## Routes

Every route needs the `manage entity types` [permission](permissions.md) (`EntityTypePolicy::manage`); others get a
`403`. The **Entity types** link shows in the application's header, after **Item types**, only with the permission.

| Action | Route | Handler |
| --- | --- | --- |
| The page, with every type (`entityTypes`), the number of entities that use each property (`propertyEntityCounts`), the number of entities of each type that have an image (`imageCounts`), the names of the item types that link to each type (`linkedItemTypes`) and of those that show each property (`fieldItemTypes`) | `GET /entity-types` | `entity_types::index` |
| Create a type and its properties | `POST /entity-types` (`precognitive()`) | `entity_types::store` |
| Rename a type, and allow an image or not | `PUT /entity-types/{entity_type}` | `entity_types::update` |
| Replace its properties | `PUT /entity-types/{entity_type}/properties` | `entity_type_properties::update` |
| Replace its header | `PUT /entity-types/{entity_type}/header` | `entity_type_headers::update` |
| Replace its card layout | `PUT /entity-types/{entity_type}/layout` | `entity_type_layouts::update` |
| Delete it | `DELETE /entity-types/{entity_type}` | `entity_types::destroy` |
| Reorder the types | `PUT /entity-types/order` | `entity_type_order::update` |

They behave like the item types' ([creating](item-types.md#creating-a-type), [editing](item-types.md#editing-a-type),
[header](item-types.md#header)), and all go through `src/actions/entity_types.rs`, each in one transaction. Entities
count where items do: a property they have a value for [can't be deleted nor change
kind](item-types.md#when-items-use-a-property), and the confirmation of a deletion says how many go with the type. A
change of the header, or of the format of a property, also gives the entities their new
[titles](entities.md#the-title).

## Properties shown by item types

An item type can show [fields of an entity](item-types.md#fields-of-an-entity) in its header and in its [card
layout](item-types.md#card-layout), like the nationality of a book's author. Renaming such a property changes nothing,
since both hold its id. Deleting it, or giving it a kind that can't be a field, takes it out of them, after a
confirmation (`actions::entity_types::replace_properties`):

1. The page asks before it sends anything, in `RemoveFieldsDialog`
   (`resources/js/components/types/remove-fields-dialog.tsx`): “Remove Nationality from the item types that show it?”,
   then “The item type Books shows Nationality in its header or on its cards.” It takes the names from `fieldItemTypes`.
   **Cancel** goes back to the unsaved properties.
2. **Save and remove** sends the properties with the ids of those that leave the item types in `remove_fields`.
3. The headers and the layouts change in the transaction that saves the properties. Templates that become identical are
   merged, and a property left without fields shows the entities' titles.

The server refuses a property missing from `remove_fields` on `item_type_fields.<property id>`
(`errors.property_in_item_types`), and saves nothing. The page then asks too, since an item type got the field after it
loaded.

A property that entities have a value for is refused before all this. `manage entity types` is enough: the user doesn't
need `manage item types`. The activity log has an entry for each item type that changed.

The item types that link to the type are locked before its own row (`ItemType::hold_linking_to`), in the order that
saving an item type takes the locks, so that the two don't block each other.

## Allowing an image

Each entity of a type can have an [image](images.md) once the type allows it: **Allow an image**, the last field of the
**Definition** step, for entity types only. An item can always have one.

`POST /entity-types` and `PUT /entity-types/{entity_type}` take `allows_image`. Left out, a new type doesn't allow it,
and an edited one stays as it is.

Turning it off deletes the images of the type's entities (`actions::entity_types::update`):

1. When entities have one, the request is refused on `images`, whose message is their number rather than a translation
   key, and nothing is saved.
2. The page asks first, in `StopImagesDialog` (`resources/js/components/types/stop-images-dialog.tsx`): “Stop allowing
   an image for Authors?”. It takes the number from `imageCounts`, or from the refusal when an image was added since the
   page loaded. **Cancel** goes back to the form as it was.
3. **Turn off and delete** sends the same request with `delete_images: true`. The option and `entities.image` change in
   one transaction, then the files are deleted.

The type's row is locked meanwhile, and saving an entity takes a shared lock on it: no image can slip in. The activity
log has one entry, the type's, with the number of images (`images`), rather than one per entity.

## Deleting a type

A type that a property of an item type links to, or whose entities are the
[value](item-types.md#a-value-for-each-entity) it associates with others, can't be deleted, whether items use the
property or not: `actions::entity_types::delete` refuses it on `entity_type` (`errors.entity_type_in_use`). The page
refuses it first, in a [refusal dialog](design.md#feedback) that names the item types from `linkedItemTypes`: “The
Authors entity type can’t be deleted”, then “A property of the item type Books links to it.” A [shared
property](item-types.md#shared-properties) that no item type uses refuses it too, with
`errors.entity_type_in_shared_property`, which the page shows in the same dialog. Otherwise, deleting works as for an
[item type](item-types.md#deleting-a-type).

## Card layout

The layout says which properties an entity's card shows under its header, and in which order. `entity_types.layout` is
JSON (`jsonb`), an `Option<EntityTypeLayout>`: a list of property ids.

```json
["01J…", "01J…"]
```

As for an item type, only placed properties are stored, a layout with nothing placed is `NULL`, and a deleted property
leaves it (`EntityTypeLayout::keeping`). Requests send the slugs, in the same shape, which `EntityTypeLayout::resolve`
turns into ids:

| Refused | Error on | Key |
| --- | --- | --- |
| No `layout`, on `PUT …/layout`. An empty list is accepted, and stores `NULL` | `layout` | `errors.required` |
| A slug that isn't a property of the type | `layout.{i}` | `errors.invalid` |
| A property already placed (on the second one) | `layout.{i}` | `errors.layout_property_twice` |
| More than 100 properties | `layout` | `errors.invalid` |

`EntityCardContent` (`resources/js/components/entities/entity-card.tsx`) renders a card: the title and subtitle, then
the listed properties that have a value, in order. A long text goes under its label, the others beside theirs. The card
has no type badge, since a page shows a single type. For now, only the previews of the **Header** and **Layout** steps
show a card: the [page of a type](entities.md#the-page) is a table.

## The interface

The **Item types** and **Entity types** pages are the same component, `TypesPage`, in
`resources/js/components/types/`, with the wizard, the edit dialogs, the header editor and the layout editor. What sets
them apart is a `TypeFamily` (`type-family.tsx`), `itemTypes` or `entityTypes`, which the components read with
`useTypeFamily()`:

| Field | What |
| --- | --- |
| `texts` | The prefix of the texts that name an item or an entity, `item_types` or `entity_types`. The texts both share are under `types`, `properties`, `header`, `entity_fields` and `layout` |
| `path` | The address of the page and of its requests |
| `areas`, `moves` | The areas of the card in the **Layout** step, and where the arrow keys take a property from each |
| `emptyLayout`, `layoutField` | A layout with nothing placed, and the layout as the server takes it |
| `examples` | The example values of the previews: `entityExamples` (`resources/js/lib/sample-values.ts`) describes Dune's author, Frank Herbert, in the order of the properties of the demo data's **Authors** |
| `card` | The card of the layout's preview |
| `imageOption` | Whether the definition has [**Allow an image**](#allowing-an-image): for entity types only |
| `links` | For item types only, what their [properties that link to entities](item-types.md#properties-that-link-to-entities) need: the entity types, and the number of items with several entities, and with values for them, in each property. Without it, the property dialog doesn't offer the kind |
| `sharing` | For item types only, the [shared properties](item-types.md#shared-properties), and the item types to tell which use each. Without it, nothing about sharing shows |
| `fieldItemTypes` | For entity types only, the names of the item types that [show each property](#properties-shown-by-item-types) |

In these components, a layout is a `Layout` (`resources/js/lib/item-layout.ts`): named areas (`Areas`), and apart from
them the fields of the entities they show. An entity type has one area, `list`, and no fields:
`resources/js/pages/EntityTypes/Index.tsx` wraps the server's list into it, and `layoutField` unwraps it.

## Activity log

Every change is in the `entity_types` log of the [activity log](activity-log.md), under its own filter, with the events
of the item types' log. A deleted type's entry keeps the number of its entities deleted with it (`entities`), and one
that no longer allows an image, the number of images deleted (`images`).
