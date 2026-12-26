# Entity types

An entity type is a kind of entity an administrator defines, the people, companies or places that items refer to, like
authors or publishers. It has the names, properties and header of an [item type](item-types.md), and its card layout is
a [single list](#card-layout). This page gives what is its own; the shared rules are in [Item types](item-types.md).

What users add to a type, on its own page, is in [Entities](entities.md).

## Data

`entity_types` (`app::models::EntityType`) has the [columns of `item_types`](item-types.md#data), but its `layout` has a
[single list](#card-layout), and it has two more, `false` by default: `allows_image` (see [allowing an
image](#allowing-an-image)) and `has_page` (see [a dedicated page](#a-dedicated-page)). Its `slug` is unique among
entity types only, so an item type may have the same one.

`entity_type_properties` (`app::models::EntityTypeProperty`) has the columns of `item_type_properties` and the same
deferrable unique constraint, on `(entity_type_id, slug)`, with two differences:

- `entity_type_id` is the type that has the property. The one that its [entities](#properties-that-link-to-entities) are
  of is `linked_entity_type_id`, which requests and pages still call `entity_type_id`, as for an item type's property.
- There is no `shared_property_id`: only item types [share properties](item-types.md#shared-properties), and
  `EntityType::save_properties` refuses `shared_property_id` and `share`.

The tables are separate from the item types' because the two will grow apart. What doesn't depend on the table is
shared:

| Module | What both kinds of types use |
| --- | --- |
| `src/models/property.rs` | `PropertyKind`, `PropertyFields`, the `Slug` rule, and `save_all`, behind the `save_properties` of both: it compares the properties of a type with the ones a form sends, refuses duplicate slugs, foreign ids, rules that make no sense and [what the values prevent](item-types.md#when-items-use-a-property), then writes them. Each property model writes its own columns, in its `TypeProperty::add` and `change` |
| `src/models/filters.rs` | `PropertyFilters`, the [filters](items.md#filters) of a list of items or of entities, and `NumberFilter`, how that of a number or a date [starts](item-types.md#default-filter). Whether a property has one is its [`filterable`](item-types.md#filterable) |
| `src/models/sort_order.rs` | `SortOrder`, the [order](items.md#sort-order) of a list of items or of entities. Whether a property is among the choices is its [`sortable`](item-types.md#sortable) |
| `src/models/rules.rs` | `PropertyRules`, the [rules](item-types.md#rules) of a property, and `TextFormat`, its formats |
| `src/models/type_rules.rs` | `TypeRules`, the [validation rules](item-types.md#validation-rules) between the properties of a type, and `TypeRuleFields`, a rule as a form sends it |
| `src/models/link.rs` | `Link`, one entity in a value, and `LinkValue`, the [value that a property associates](item-types.md#a-value-for-each-entity) with each |
| `src/models/entity_field.rs` | `EntityField` and `FieldChoices`: the [fields of an entity](item-types.md#fields-of-an-entity) that another type shows, and `LinkedEntity`, the entity it takes them from |
| `src/models/header.rs` | `Header` and `HeaderFields`: the [header](item-types.md#header), with the [display](item-types.md#rendering) of each property, and its validation; `HeadedType`, a type whose header gives a title and a subtitle |
| `src/models/sort_title.rs` | `SortTitle`, what the lists of a type [sort by](item-types.md#sort-title) in the order of titles, its validation, and what an item or an entity stores for it |
| `src/models/values.rs` | `resolve_values`, which checks the values of an [item](items.md#validation) or an [entity](entities.md) against the properties of its type |
| `src/models/records.rs` | `Records`, the queries on the values of items or of entities: how many use a property or an entity, deleting the values associated with entities, and writing the [titles](entities.md#the-title) |
| `src/models/layout.rs` | The check of placed properties, behind `ItemTypeLayout` and `EntityTypeLayout`, and of the [fields of an entity](item-types.md#fields-of-an-entity) on a card |
| `src/actions/values.rs` | `checked`, which checks the values a form sends, links included, and `record`, which logs them with the titles of their entities |

## Routes

Every route needs the `manage entity types` [permission](permissions.md) (`EntityTypePolicy::manage`); others get a
`403`. The **Entity types** link shows in the application's header, after **Item types**, only with the permission.

| Action | Route | Handler |
| --- | --- | --- |
| The page, with every type (`entityTypes`), the number of entities that use each property (`propertyEntityCounts`), the number with [several entities](item-types.md#when-items-use-a-property) in each (`severalValuesEntityCounts`) and with [values for them](item-types.md#deleting-the-values) (`linkValueEntityCounts`), those with dates of each [precision](item-types.md#precision-of-a-date) (`dateEntityCounts`), the number of images in each [gallery](item-types.md#deleting-a-gallery) (`galleryImageCounts`), the number of entities of each type that have an image (`imageCounts`), the names of the item types and of the other entity types that link to each type (`linkedItemTypes`, `linkedEntityTypes`), and the names of the types that show each property (`showingTypes`) | `GET /entity-types` | `entity_types::index` |
| Create a type and its properties | `POST /entity-types` (`precognitive()`) | `entity_types::store` |
| Rename a type, and give its entities an image and a page or not | `PUT /entity-types/{entity_type}` | `entity_types::update` |
| Replace its properties | `PUT /entity-types/{entity_type}/properties` | `entity_type_properties::update` |
| Replace its header | `PUT /entity-types/{entity_type}/header` | `entity_type_headers::update` |
| Replace its [sort title](item-types.md#sort-title) | `PUT /entity-types/{entity_type}/sort-title` | `entity_type_sort_titles::update` |
| Replace its card layout | `PUT /entity-types/{entity_type}/layout` | `entity_type_layouts::update` |
| Delete it | `DELETE /entity-types/{entity_type}` | `entity_types::destroy` |
| Reorder the types | `PUT /entity-types/order` | `entity_type_order::update` |

They behave like the item types' ([creating](item-types.md#creating-a-type), [editing](item-types.md#editing-a-type),
[header](item-types.md#header)), and all go through `src/actions/entity_types.rs`, each in one transaction. Entities
count where items do: a property they have a value for [can't be deleted, nor change kind or entity
type](item-types.md#when-items-use-a-property), but for the deletion of a [gallery](item-types.md#deleting-a-gallery),
and the confirmation of a deletion says how many go with the type. A change of the header, of the sort title or of the
format of a property also gives the entities, and what shows them, their new [titles](entities.md#the-title).

## Properties that link to entities

A property of an entity type can link to entities too, of any type, its own included: a publisher to its country, or to
the publisher that owns it. It follows the [rules of an item type's](item-types.md#properties-that-link-to-entities),
[the value for each entity](item-types.md#a-value-for-each-entity) included. It can't [link to
items](item-types.md#properties-that-link-to-items), which aren't shared. Two things are particular to entity types.

**A new type can't link to itself,** since it doesn't exist while the wizard is open. Add such a property afterwards,
from **Properties**.

**A title can't need itself.** The [stored title](entities.md#titles-made-of-other-entities) of an entity is made from
those of the entities in its type's title, so a header that would loop is refused:

| Refused | Error on | Key |
| --- | --- | --- |
| A property that links to its own type, in a title or a subtitle | `header.templates.{i}.{title\|subtitle}.{j}.property` | `errors.header_own_type` |
| A property whose entities need, for their title, that of this type, directly or through other types | `header.templates.{i}.title.{j}.property` | `errors.header_loop` |
| The same, when the property is already in the title and starts to link to such a type | `properties.{i}.entity_type_id` | `errors.header_loop` |

**A [sort title](item-types.md#sort-title) can't need itself** either, since an entity in it counts by its own sort
title. The errors are alike: `errors.sort_title_own_type` and `errors.sort_title_loop`, on `sort_title.{i}.{j}`, and the
second one on `properties.{i}.entity_type_id` for a property that starts to link to such a type. A type without a custom
order needs no other type's: it counts by its title, then its subtitle.

The message names the property. A property that links to its own type stays allowed in the form and on the card, and the
header and sort title editors don't offer it. When a property of the header or of the sort title starts to link to its
own type, saving the properties takes it out, as for a [kind that no longer fits](item-types.md#when-properties-change).
A stored subtitle only shows titles, so it may show a type whose title or subtitle shows this one.

`Titles::loop_through` and `sort_loop_through` (`src/models/titles.rs`) find a loop once the header, the sort title or
the properties are written, in their transaction, which they cancel. Two headers, or two sort titles, that are fine
alone could loop together, so both saves first lock every entity type.

### Locks

Every transaction takes its locks in the same order, after those of the [shared properties and the item
types](item-types.md#locks):

1. **The entity types, all of them, by id,** in one query. Renaming or deleting a type locks its row only.
   - **What changes the titles that others show** locks them for itself (`EntityType::lock_all`): saving an entity, a
     [merge of two](entities.md#merging-two-entities), a change of a header, of a sort title, of properties, of a layout
     or of the order of the types, an update of the [table of ISBNs](item-types.md#updating-the-table) and a change of
     the [application's language](item-types.md#precision-of-a-date).
   - **What only reads them** shares them (`EntityType::hold_all`): saving an item, and writing the titles of the items
     of a type whose header, sort title or format changed. Saving an item type shares the types it links to
     (`EntityType::hold`).
2. **The links of the user's items,** when saving or deleting an item, for [its own](items.md#saving-the-links), but not
   for a change of several items, which leaves the links as they are: an advisory lock (`hold_user`), and not the user's
   row, which an [assistant's review](mcp.md#writing-in-two-steps) locks before the types.
3. **The entities and the items,** in the order that [saving one](entities.md#titles-made-of-other-entities) follows. A
   change of [several items](items.md#several-items-at-once), or of an item and those it links to, locks them by id.

`tests/concurrent_saves.rs` runs two saves at once against these rules.

## Properties shown by other types

An item type, or another entity type, can show [fields of an entity](item-types.md#fields-of-an-entity) in its header
and in its card layout, like the nationality of a book's author, or the continent of a publisher's country. Renaming
such a property changes nothing, since both hold its id. Deleting it, or giving it a kind that can't be a field, takes
it out of them, after a confirmation (`actions::entity_types::replace_properties`):

1. The page asks before it sends anything, in `RemoveFieldsDialog`
   (`resources/js/components/types/remove-fields-dialog.tsx`): “Remove Nationality from the types that show it?”, then
   “The type Books shows Nationality in its header or on its cards.” It takes the names from `showingTypes`. **Cancel**
   goes back to the unsaved properties.
2. **Save and remove** sends the properties with the ids of those that leave the other types in `remove_fields`.
3. The headers and the layouts change in the transaction that saves the properties. Templates that become identical are
   merged, a property left without fields shows the entities' titles, and items and entities get the titles this makes.

The server refuses a property missing from `remove_fields` on `shown_fields.<property id>`
(`errors.property_in_other_types`), and saves nothing. The page then asks too, since another type got the field after it
loaded.

A property that entities have a value for is refused before all this. `manage entity types` is enough: the user doesn't
need `manage item types`. The activity log has an entry for each type that changed.

The item types that link to the type are locked before the entity types (`ItemType::hold_linking_to`), in the [order of
the locks](#locks).

## Allowing an image

Each entity of a type can have an [image](images.md) once the type allows it: **Allow an image**, in the **Definition**
step, for entity types only. An item can always have one.

`POST /entity-types` and `PUT /entity-types/{entity_type}` take `allows_image`. Left out, a new type doesn't allow it,
and an edited one stays as it is.

Turning it off deletes the images of the type's entities (`actions::entity_types::update`):

1. When more entities have one than `delete_images` accepts, 0 when it's left out, the request is refused on `images`,
   whose message is their number rather than a translation key, and nothing is saved.
2. The page asks first, in `StopImagesDialog` (`resources/js/components/types/stop-images-dialog.tsx`): “Stop allowing
   an image for Authors?”. It takes the number from `imageCounts`, or from the refusal when an image was added since the
   page loaded. **Cancel** goes back to the form as it was.
3. **Turn off and delete** sends the same request with the number that the dialog showed, like `delete_images: 3`. The
   option and `entities.image` change in one transaction, then the files are deleted. The
   [galleries](images.md#galleries) stay: they are properties of the type. When there are more images by then, the
   request is refused again, and the same dialog opens with the new number.

The number says how many images are deleted, not which ones: when one was removed and another added, nothing is asked
again.

The type's row is locked meanwhile, and saving an entity takes a shared lock on it: no image can slip in. The activity
log has one entry, the type's, with the number of images (`images`), rather than one per entity.

## A dedicated page

Each entity of a type has [a page of its own](entities.md#the-page-of-an-entity) once the type asks for it: **Dedicated
page**, the last field of the **Definition** step, for entity types only. An item always has one.

`POST /entity-types` and `PUT /entity-types/{entity_type}` take `has_page`, with the same defaults as `allows_image`.
Without it, nothing links to such a page, and its address answers `404`. Turning it off deletes nothing.

## Deleting a type

A type that a property of an item type or of another entity type links to, or whose entities are the
[value](item-types.md#a-value-for-each-entity) it associates with others, can't be deleted, whether the property has
values or not: `actions::entity_types::delete` refuses it on `entity_type` (`errors.entity_type_in_use`). A type that
only links to itself can be. The page refuses it first, in a [refusal dialog](design.md#feedback) that names the types
from `linkedItemTypes` and `linkedEntityTypes`: “The Countries entity type can’t be deleted”, then “A property of the
entity type Publishers links to it.” A [shared property](item-types.md#shared-properties) that no item type uses refuses
it too, with `errors.entity_type_in_shared_property`, which the page shows in the same dialog. Otherwise, deleting works
as for an [item type](item-types.md#deleting-a-type).

## Card layout

The layout says which properties an entity's card shows under its header, and in which order. `entity_types.layout` is
JSON (`jsonb`), an `Option<EntityTypeLayout>`: `list`, property ids in their order, and `fields`, what the card shows of
each entity they link to, as in an [item type's](item-types.md#shape-1).

```json
{
  "list": ["01J…", "01J…"],
  "fields": { "01J…": [{ "property": "01J…", "prefix": "", "suffix": "", "secondary": false }] }
}
```

As for an item type, only placed properties are stored, a layout with nothing placed is `NULL`, and what no longer fits
leaves it (`EntityTypeLayout::keeping`). Requests send the slugs, in the same shape, which `EntityLayoutFields::resolve`
turns into ids:

| Refused | Error on | Key |
| --- | --- | --- |
| No `layout`, or an empty object, on `PUT …/layout`. An empty `list` is accepted, and stores `NULL` | `layout` | `errors.required` |
| A slug that isn't a property of the type | `layout.list.{i}` | `errors.invalid` |
| A property already placed (on the second one) | `layout.list.{i}` | `errors.layout_property_twice` |
| More than 100 properties | `layout.list` | `errors.invalid` |
| Fields for a property that isn't placed, or that the header would refuse | `layout.fields.{slug}…` | As for an [item type](item-types.md#validation-1) |

`EntityCardContent` (`resources/js/components/entities/entity-card.tsx`) renders a card: the title and subtitle, then
the listed properties that have a value, in order. A long text and a gallery go under their label, the others beside
theirs. The card has no type badge, since a page shows a single type. Only the previews of the **Header** and **Layout**
steps show a card: the [page of a type](entities.md#the-page-of-a-type) is a table. The [page of an
entity](entities.md#the-page-of-an-entity) shows the same properties (`EntityProperties`).

## The interface

The **Item types** and **Entity types** pages are the same component, `TypesPage`, in `resources/js/components/types/`,
with the wizard, the edit dialogs, the header editor, the sort title editor and the layout editor. What sets them apart
is a `TypeFamily` (`type-family.tsx`), `itemTypes` or `entityTypes`, which the components read with `useTypeFamily()`:

| Field | What |
| --- | --- |
| `texts` | The prefix of the texts that name an item or an entity, `item_types` or `entity_types`. The texts both share are under `types`, `properties`, `header`, `sort_title`, `type_rules`, `entity_fields` and `layout` |
| `path` | The address of the page and of its requests |
| `areas`, `moves` | The areas of the card in the **Layout** step, and where the arrow keys take a property from each |
| `emptyLayout`, `layoutField` | A layout with nothing placed, and the layout as the server takes it |
| `examples` | The example values of the previews: `entityExamples` (`resources/js/lib/sample-values.ts`) describes Dune's author, Frank Herbert, in the order of the properties of the demo data's **Authors** |
| `card` | The card of the layout's preview |
| `recordOptions` | Whether the definition has [**Allow an image**](#allowing-an-image) and [**Dedicated page**](#a-dedicated-page): for entity types only |
| `links` | What [properties that link to entities](item-types.md#properties-that-link-to-entities) need: the entity types, and the number of items, or of entities, with several entities, and with values for them, in each property, the number of images in each gallery and, for item types, how many items are [linked to](item-types.md#when-items-are-linked) through each |
| `sharing` | For item types only, the [shared properties](item-types.md#shared-properties), and the item types to tell which use each. Without it, nothing about sharing shows |
| `showingTypes` | For entity types only, the names of the types that [show each property](#properties-shown-by-other-types) |

In these components, a layout is a `Layout` (`resources/js/lib/item-layout.ts`): named areas (`Areas`), and apart from
them the fields of the entities they show. An entity type has one area, `list`.

## Activity log

Every change is in the `entity_types` log of the [activity log](activity-log.md), under its own filter, with the events
of the item types' log. A deleted type's entry keeps the number of its entities deleted with it (`entities`), and one
that no longer allows an image, the number of images deleted (`images`).
