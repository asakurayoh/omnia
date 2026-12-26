# Item types

An item type is a kind of item an administrator defines, like books, DVDs, vinyls or figurines: its names, the
properties every item of that type will have, its [header](#header), which properties make an item's title and
subtitle, its [sort title](#sort-title), what the lists sort by when it isn't these two, and its [card
layout](#card-layout), which properties an item's card shows under the header, and where, and its [validation
rules](#validation-rules), what the properties require of each other. Users then add
[items](items.md) of these types to their collection.

[Entity types](entity-types.md) share most of these rules and of this code.

## Data

`item_types` (`app::models::ItemType`):

| Column | What |
| --- | --- |
| `id` | A ULID (`laravel::str::Ulid`), generated on creation, so ids in URLs don't count the types |
| `singular`, `plural` | The names, in French or English whatever the application's language |
| `gender` | `masculine` or `feminine` (`Gender`), so French text can say « Nouvelle figurine » or « Nouveau livre » |
| `slug` | Required and unique |
| `position` | The order of the list. A new type goes at the end |
| `header` | JSON, required, set when the type is created: its [header](#header) |
| `sort_title` | JSON, nullable: its [sort title](#sort-title). `NULL` for the title, then the subtitle |
| `layout` | JSON, nullable: its [card layout](#card-layout). `NULL` when nothing is placed |
| `validation` | JSON, nullable: its [validation rules](#validation-rules), what its properties require of each other. `NULL` without any |

`header` has no default, and existing rows get no backfill, since there is no production data: a development database
that already has item types needs `ddev laravel migrate:fresh --seed`. `layout` is nullable, without a default: a type
with `NULL` shows nothing under its items' header until an administrator sets its layout.

`item_type_properties` (`app::models::ItemTypeProperty`), deleted with their type, one by one so that the
[activity log](activity-log.md) records each (`actions::item_types::delete`):

| Column | What |
| --- | --- |
| `id`, `item_type_id` | ULIDs, like the type's |
| `shared_property_id` | The [shared property](#shared-properties) it uses, or `NULL`. A type uses each only once |
| `label` | The name of the property |
| `slug` | Required, and unique within its type |
| `kind` | `text`, `long_text`, `number`, `boolean`, `date`, `url`, `entity`, `gallery` or `item` (`PropertyKind`) |
| `required` | Whether every item must fill it |
| `entity_type_id` | For the `entity` kind only, the [entity type](entity-types.md) it links to; `NULL` for the others. Without a cascade: a type that a property links to [can't be deleted](entity-types.md#deleting-a-type) |
| `multiple` | For the `entity` and `item` kinds only, whether an item may link to several (**Several values**). `false` by default |
| `linked_item_types` | JSONB, for the `item` kind only: the [types of the items](#properties-that-link-to-items) it links to, `"all"` or a list of ids; `NULL` for the others |
| `two_way`, `other_label` | For a shared property of the `item` kind only: whether its links [show on both items](#two-way-properties), and what the other one says, if it isn't the same |
| `link_value` | JSONB, nullable: the [value associated with each entity](#a-value-for-each-entity), only with `multiple` |
| `rules` | JSONB, nullable: [what its values must respect](#rules), like a format, limits or a precision |
| `filterable` | Boolean: whether the lists have a filter for the property. Its [default](#filterable) depends on the kind |
| `default_filter` | `exactly` or `between` (`NumberFilter`): how the [filter](#default-filter) of a number or a date starts. `exactly` by default, and always for the other kinds |
| `sortable` | Boolean, `false` by default: whether the lists can be [sorted](#sortable) by the property |
| `position` | The order of the properties within their type |

`shared_properties` (`app::models::SharedProperty`) has the `label`, `slug`, `kind`, `entity_type_id`, `multiple`,
`linked_item_types`, `two_way`, `other_label`, `link_value`, `rules`, `filterable`, `default_filter` and `sortable` of
each [shared property](#shared-properties). Its slug isn't unique there, only in the types that use it.

A type's [items](items.md), every user's, go with it (see [deleting a type](#deleting-a-type)).

A slug is lowercase letters and digits, in words joined by single hyphens (the `Slug` rule, in `src/models/property.rs`,
`errors.slug_format`). The form suggests it from the plural or the label, and the server only checks it: an empty slug
is refused (`errors.required`), never generated. Renaming a type or a property keeps its slug, and only the
administrator changes it. A type's slug is the address of its [page in the collection](items.md#the-page),
`/collection/{slug}`, so changing it breaks the links to the old one.

[`spatie-laravel-sluggable`](https://spatie.be/docs/laravel-sluggable-rust) is installed, its provider registered in
`src/app.rs`, but no model uses it yet.

## The page

`/item-types` (`item_types::index`) is for users with the `manage item types` [permission](permissions.md)
(`ItemTypePolicy::manage`); others get a `403`. The **Item types** link shows in the application's header only for them.

Each type is a card with its plural name and its number of properties, dragged by its grip to reorder once there are at
least two. Its actions are **Edit**, for the definition, a **Configure** menu with **Properties**, **Header**, **Sort
title** and **Layout** (a card with more than three actions groups them in a [menu](design.md#menus)), and the delete
button, which asks first. A last box, **New item type**, adds one; with no type yet, an empty state invites to create
the first one.

Besides `itemTypes`, each with its `items_count` (`load_count(ItemType::items)`), the page gets `propertyItemCounts`:
for each property that items use, the number of items, every user's, that have a value for it (`Item::property_uses`,
which reads the counts of this page). A property without one is left out. The confirmation of a deletion and the
Properties dialog word their messages with them (see [when items use a property](#when-items-use-a-property)). It also
gets `severalValuesItemCounts`, the number of items with several entities in each property, `linkValueItemCounts`, the
number with a [value for an entity](#a-value-for-each-entity) in each, `dateItemCounts`, the number with dates of each
[precision](#precision-of-a-date), `galleryImageCounts`, the number of images in each [gallery](#deleting-a-gallery),
`linkedTypeItemCounts`, the number of items of each type that others [link to](#when-items-are-linked) through each
property, `losingLinkCounts`, the number of items that lose a link [with each type](#deleting-a-type), and
`entityTypes`, with their properties: the property dialog offers the types, and the header and layout editors their
[fields](#fields-of-an-entity). `sharedProperties` lists the [shared properties](#shared-properties), oldest first, for
their section under the types.

| Action | Route | Handler |
| --- | --- | --- |
| Create a type and its properties | `POST /item-types` | `item_types::store` |
| Rename a type | `PUT /item-types/{item_type}` | `item_types::update` |
| Replace its properties | `PUT /item-types/{item_type}/properties` | `item_type_properties::update` |
| Replace its header | `PUT /item-types/{item_type}/header` | `item_type_headers::update` |
| Replace its [sort title](#sort-title) | `PUT /item-types/{item_type}/sort-title` | `item_type_sort_titles::update` |
| Replace its card layout | `PUT /item-types/{item_type}/layout` | `item_type_layouts::update` |
| Delete it | `DELETE /item-types/{item_type}` | `item_types::destroy` |
| Reorder the types | `PUT /item-types/order` | `item_type_order::update` |
| Create a shared property | `POST /item-types/shared-properties` | `shared_properties::store` |
| Change it for every type | `PUT /item-types/shared-properties/{shared_property}` | `shared_properties::update` |
| Delete it | `DELETE /item-types/shared-properties/{shared_property}` | `shared_properties::destroy` |
| Stop sharing it | `DELETE /item-types/shared-properties/{shared_property}/sharing` | `shared_property_sharing::destroy` |

Each change shows a toast, except reordering: the cards move at once, before the server answers. Every change is in the
[activity log](activity-log.md).

## Creating a type

**New item type** opens a dialog in four [steps](design.md#dialogs-in-steps):

1. **Definition**: singular, plural, gender and slug. The fields have no placeholders. The plural is suggested from
   the singular, and the slug follows the plural, until the administrator edits them. The gender's help adds a French
   example built from the singular, like « Nouveau livre » or « Nouvel album », once the singular is filled in. The
   button to the next step checks these fields on the server with
   [Precognition](https://laravel.com/rust/docs/0.x/validation#precognition) (`POST /item-types` is
   `precognitive()`), so a taken slug shows before the second step.
2. **Properties**: at least one (`errors.properties_required`). Each property opens in a second dialog over the first,
   and the list reorders by dragging. [Entity](#properties-that-link-to-entities) properties have more fields. A row
   under the list opens the [validation rules](#validation-rules).
3. **Header**: the [templates](#header) and the subtitle position, prefilled with the
   [default](#default-and-generate-fallbacks), so the step works without a change. Its button to the next step checks
   that each template has a title.
4. **Layout**: the [card layout](#card-layout), with every property in **Available properties**, so **Create** works
   without a change and the cards show nothing under their header.

The precognitive call of step 1 checks only the definition's fields, so the header and the layout missing from its data
are fine.

**Create** sends the whole type in one request, saved in one transaction (`item_types::create`, in
`src/actions/item_types.rs`). The header and the layout in the request name their properties by slug, since new
properties have no id yet. The action gives each new property its ULID up front, resolves the header's and the layout's
slugs to those ids, inserts the type with its final header and layout, then saves the properties with those ids, so the
`created` entry of the activity log holds the real ones. `layout` is optional in `StoreItemType`: left out, the type has
none. So are the [validation rules](#validation-rules), in `validation`, named and resolved the same way. When the
server refuses the request, the wizard goes back to the step of the first error: the definition, the properties with
their rules, or the header.

Going back to step 2 saves nothing, so step 3 keeps its templates when it comes back: it drops the properties that were
removed or are no longer [eligible](#eligible-properties), then the templates left with an empty title, and falls back
to the default if none is left. It also drops the [fields](#fields-of-an-entity) that a property no longer offers, after
a change of its **Type** or its **Entity type**. When a property or a field was dropped, templates that became identical
are merged, keeping the first, as the server does (see [when properties change](#when-properties-change)); otherwise
identical templates stay. Step 4 keeps its layout too, keyed by the keys of the properties' rows rather than by slug, so
a renamed slug stays where it was: a deleted property leaves it, a new one is available, and a property keeps the fields
it still offers (`keepLayout`, in `resources/js/lib/item-layout.ts`).

The plural suggestions come from `resources/js/lib/plural.ts`: French rules and the `pluralize` package for English.
When the two disagree, both are offered, the application's language first.

## Properties that link to entities

A property of the `entity` kind links the items of its type to [entities](entities.md), like a book to its authors. The
property dialog then asks for its **Entity type** and whether it takes **Several values**. Without any entity type, the
kind is disabled in the list, and its hint says to create one first. An [item](items.md#links-to-entities) holds the ids
of its entities.

`ItemType::save_properties` checks these properties, at creation as in the Properties dialog:

| Refused | Error on | Key |
| --- | --- | --- |
| No entity type | `properties.{i}.entity_type_id` | `errors.required` |
| An entity type that doesn't exist | The same | `errors.invalid` |

For the other kinds, it ignores `entity_type_id` and `multiple`, and stores `NULL` and `false`. The properties of entity
types link to entities by the same rules, with [a few of their own](entity-types.md#properties-that-link-to-entities).

### A value for each entity

With **Several values**, a property can also associate one value with each entity, like the role of each actor in a film
(**Associate a value with each entity**). `link_value` (`LinkValue`, in `src/models/link.rs`) says which:

```json
{ "label": "Role", "kind": "text", "entity_type_id": null, "required": false }
```

| Key | What |
| --- | --- |
| `label` | **Value label**: what the value is called in the form |
| `kind` | **Value kind**: any [kind](#data) but `long_text`, `url`, `gallery` and `item` (`PropertyKind::fits_link_value`) |
| `entity_type_id` | For the `entity` kind only, the type of the entities it can be. Like the property's own, that type can't be deleted |
| `required` | **Value required for each entity** |
| `rules` | [What each value must respect](#rules), left out without any |

`ItemType::save_properties` checks it, under `properties.{i}.link_value.`:

| Refused | Error on | Key |
| --- | --- | --- |
| No label, or one of more than 255 characters | `label` | `errors.required`, `errors.too_long` |
| `long_text`, `url`, `gallery` or `item` | `kind` | `errors.invalid` |
| No entity type for the `entity` kind, or one that doesn't exist | `entity_type_id` | `errors.required`, `errors.invalid` |

For another kind of property, or without **Several values**, it ignores `link_value` and stores `NULL`. How items hold
the values is in [items](items.md#the-value-of-a-link).

## Properties that link to items

A property of the `item` kind links the items of its type to [other items](items.md#links-to-other-items) of the same
user, like a book to its sequel. It's for item types only: everyone shares the entities, not the items. An entity type
refuses it on `properties.{i}.kind` (`errors.invalid`).

**Item types** says what it can link to (`LinkedItemTypes`, in `src/models/item_link.rs`): `"all"`, which has the types
added later too, or a list of ids, its own type included. A new type can't name itself, since it doesn't exist while the
wizard is open: choose **All item types**, or add the property afterwards, from **Properties**.

`ItemType::save_properties` and `actions::shared_properties` check it (`check_item_types`, in `src/models/property.rs`):

| Refused | Error on | Key |
| --- | --- | --- |
| No item type | `properties.{i}.linked_item_types` | `errors.required` |
| An item type that doesn't exist | The same | `errors.invalid` |
| The same label both ways | `properties.{i}.other_label` | `errors.other_label_same` |

It's never in a [header](#eligible-properties) nor in a [sort title](#fitting-properties), and has no
[filter](#filterable), not even for the empty ones. The Layout step places it like any other.

### Two-way properties

With **Two-way**, which only a [shared property](#shared-properties) has, each link shows on both items. **Label the
other way** is what the other item says: with **Sequel to** and **Prequel to**, linking Dune Messiah to Dune writes
“Prequel to: Dune Messiah” on Dune. Such a property then has two fields, always together, in the form and on the card.
Without a second label, both items have the same label and a single field, like **Other editions**.

- **It always takes several values and is never required:** `check_item_types` sets both, whatever the request says.
  Without being shared, `two_way` and `other_label` are ignored.
- **It can link to an item whose type doesn't use it.** The link is kept, and shows on that side once the type uses the
  property.
- **On the page,** the other side has the key of the property followed by `.other` (`otherSide`, in
  `resources/js/lib/item-links.ts`), as `LinkField` writes it on the server. `withSides` adds it to a list of
  properties, and `cardAreas` places it under its property.

### When items are linked

While items are linked through a property, these changes are refused, besides [those of any
property](#when-items-use-a-property):

| Refused | Error on | Key |
| --- | --- | --- |
| Checking or unchecking **Two-way** | `properties.{i}.two_way` | `errors.property_linked` |
| Adding or removing the second label. Changing its text is allowed | `properties.{i}.other_label` | `errors.property_linked` |
| Leaving out a type of the items that are linked to | `properties.{i}.linked_item_types` | `errors.property_links_to_type` |
| No longer sharing a two-way property | `shared_property` | `errors.shared_property_two_way` |

They are cases of `RefusedChange`, which the page refuses first too, in the same dialogs, from `propertyItemCounts` and
`linkedTypeItemCounts`. For a shared property, the keys are `errors.shared_property_linked` and
`errors.shared_property_links_to_type`, under `property`, with the names of the types that use it.

## Rules

A property may limit its values. Its `rules` (`PropertyRules`, in `src/models/rules.rs`), and those of the [value for
each entity](#a-value-for-each-entity), hold only what is set, so a property without rules stores `NULL`:

```json
{ "min": 1450, "max": 2100 }
```

| Kind | Rules | In the dialog |
| --- | --- | --- |
| `text` | `format`: `isbn` or `barcode`, left out for any text | **Validation/Format** |
| `text` without a format, `long_text` | `min_length`, `max_length`: how many characters | **Minimum length**, **Maximum length** |
| `number` | `min`, `max`: both are accepted values | **Minimum**, **Maximum** |
| `date` | `precision`: `year`, `month` or `day`, left out when it's **Chosen in the form** | **Precision** |
| `gallery` | `max_images`, always there | **Maximum number of images** |

`ItemType::save_properties` drops the rules that the kind doesn't have, then refuses, under `properties.{i}.rules.` or
`properties.{i}.link_value.rules.`:

| Refused | Error on | Key |
| --- | --- | --- |
| An unknown format or precision, or a limit that isn't a whole number or is past ±(2^53 − 1) | The rule | `errors.invalid` |
| A length under 1, or over 255 for a text | The rule | `errors.between`, `errors.at_least` |
| A minimum above the maximum | `min`, `min_length` | `errors.min_above_max` |
| A maximum of images under 1 or over 50 | `max_images` | `errors.between` |

The dialog checks the same (`rulesErrors`, in `resources/js/lib/property-rules.ts`). What the rules refuse in a value is
in [items](items.md#rules-of-a-property).

New rules change no value. A precision can't be fixed [while dates have another one](#when-items-use-a-property). The
values that the other rules refuse stay, and show, until the next save of their item or entity, which must correct them.
One refused for its format only can also stay as it is (see [saving despite the
format](items.md#saving-despite-the-format)). A new format gives items and entities their new
[titles](entities.md#the-title).

### Precision of a date

A date is as precise as what is known of it: a year, a month or a day (`DatePrecision`, in `src/models/date.rs`). It is
[stored](items.md#data) as it was entered, and shows in words, in the application's language, without anything it
doesn't say:

| Precision | Stored | In English | In French |
| --- | --- | --- | --- |
| `year` | `1965` | 1965 | 1965 |
| `month` | `1965-08` | August 1965 | août 1965 |
| `day` | `1965-08-01` | August 1, 1965 | 1er août 1965 |

- **By default, each date chooses its own** (**Chosen in the form**). With a precision in the rules, the property takes
  that one only.
- **The server and the page both have the rules,** `PartialDate::parse` and `PartialDate::show` on one side, `parseDate`
  and `showDate` (`resources/js/lib/dates.ts`) on the other. Both run the cases of `tests/fixtures/dates.json`: add
  yours there when you change a rule.
- **The titles that show a date are computed again when the language changes** (`actions::language::change`), since the
  titles and the [sort titles](items.md#sort-title) are stored.

### The maximum of a gallery

A property of kind `gallery` holds [several images](images.md#galleries), apart from the image of the item or the
entity. It takes 10, unless its `max_images` says otherwise, from 1 to 50 (`PropertyRules::most_images`). A gallery
without the rule gets 10 when the properties are saved.

Lowering the maximum deletes nothing: a gallery that has more keeps its images, but [takes no
other](images.md#sending-them) until it has fewer. **Required** means at least one image.

### Formats

A format (`TextFormat`) verifies a check digit, and decides how a text is accepted, stored and shown:

| | ISBN | Barcode |
| --- | --- | --- |
| Accepted, spaces and hyphens aside | 13 digits that start with 978 or 979, or 10, the last of which may be `X` or `x` | A UPC of 12 digits, or an EAN of 8 or 13 |
| Stored (`normalize`) | The digits, and a capital `X` | The digits |
| Shown (`show`) | `978-2-07-036822-8`, `2-07-036822-X` | The digits |

- **The hyphens of an ISBN are at their official places,** which depend on its country and its publisher: see [the
  table of ISBNs](#the-table-of-isbns). An ISBN whose range the table doesn't have, or that isn't assigned, shows its
  digits alone.
- **A text that isn't in the format shows as it is,** which is how a value [saved despite its
  error](items.md#saving-despite-the-format) shows as typed.
- **The server and the page both have the formats,** `normalizeText` and `showText` being the page's. Both run the cases
  of `tests/fixtures/text-formats.json`: add yours there when you add a format or change one.

### The table of ISBNs

The International ISBN Agency publishes the ranges that it assigns, and changes them often. Omnia keeps a table reduced
from them (`IsbnRanges`, in `src/models/isbn.rs`). For each registration group, a country or a language, it has the first
number of each range, on 7 digits, and the length of the publishers in it, 0 when the range isn't assigned:

```json
{ "978-2": [[0, 2], [2000000, 3], [3500000, 5]] }
```

An ISBN is split into its prefix, its group, its publisher, its title and its check digit. One of 10 digits is read as if
978 came before it.

- **Omnia ships with a copy,** `resources/isbn-ranges.json`, used while the database has none: a new installation, or one
  that can't reach the agency.
- **The database has the last one downloaded,** in the only row of `isbn_ranges` (`IsbnTable`), with the date of the
  agency's file, `published_at`. Showing an ISBN never calls the network.
- **The page gets the same table,** in the shared prop `isbnRanges`, for signed-in users only. It's an `inertia::once`
  prop, so the browser keeps it rather than getting it with every page. Its key has the version of the table, so the
  first visit after an update gets the new one, and it expires after 7 days. `useFormats` reads it and `splitIsbn`
  (`resources/js/lib/isbn.ts`) applies it.

#### Updating the table

`actions::isbn_table::update` downloads the [agency's file](https://www.isbn-international.org/export_rangemessage.xml).
The [scheduler](help/en/server-reference.md#processes) runs it every week, and `ddev laravel isbn:update` at once.

- **The request** goes to the agency's HTTPS address only, without following redirects, and says nothing about the
  installation. It has a minute, and 2 MB at most.
- **A file is refused** when it can't be read, has no group, has ranges that can't be right, is older than the table, or
  is dated more than a day ahead, which would refuse the next ones. A refusal or a failed download is logged as an error,
  and leaves the table and the titles as they were.
- **The table is replaced only when its ranges changed,** whatever the date of the file. The first update always counts as
  a change.
- **The [titles and the sort titles](entities.md#the-title) that show an ISBN are computed again** in the same
  transaction, under the [locks](entity-types.md#locks) that a change of a header takes. No stored ISBN changes.

To refresh the copy that Omnia ships with, run `ddev laravel isbn:update`, then replace the file with the table it saved:

```sh
ddev exec psql -At <<'SQL' > resources/isbn-ranges.json
SELECT format(E'{\n"published_at": "%sZ",\n"ranges": {\n%s\n}\n}', to_char(published_at, 'YYYY-MM-DD"T"HH24:MI:SS'),
    (SELECT string_agg(format('"%s": %s', key, value), E',\n' ORDER BY key) FROM jsonb_each(ranges)))
FROM isbn_ranges;
SQL
```

## Editing a type

Each step opens alone. Saving the properties sends the whole list in its order, saved in one transaction
(`item_types::replace_properties`): a property with an `id` is updated, one without is added, and the ones left out are
deleted, one by one so that the [activity log](activity-log.md) records each. An `id` from another type is refused, and
so are two properties with the same slug. Properties can swap their slugs in one save: the unique constraint on
`(item_type_id, slug)` is `DEFERRABLE INITIALLY DEFERRED`, so PostgreSQL checks it at commit. Deleting a property, or
changing its kind, is refused while items use it (see [when items use a property](#when-items-use-a-property)), and
otherwise can change the header, the sort title and the [validation rules](#when-the-properties-of-a-rule-change), or
refuse the save (see [when properties change](#when-properties-change)). The same request holds the [validation
rules](#saving-them).

Saving the header sends `{ "header": … }` to `PUT /item-types/{item_type}/header`, with properties named by slug,
as at creation. `item_type_headers::update` (`ItemTypePolicy::manage`) calls `item_types::replace_header`, which
resolves the slugs to ids among the type's properties and updates the type through its model, so the activity log
records it. The toast is `types.header_saved`.

Saving the [sort title](#sort-title) works the same way: `{ "sort_title": … }` to
`PUT /item-types/{item_type}/sort-title`, by slug, `item_type_sort_titles::update` and `item_types::replace_sort_title`,
with the toast `types.sort_title_saved`.

Saving the layout works the same way: `{ "layout": … }` to `PUT /item-types/{item_type}/layout`, by slug,
`item_type_layouts::update` and `item_types::replace_layout`, with the toast `types.layout_saved`. Its **Save** stays
disabled until something has changed (`form.isDirty`).

### When items use a property

While at least one item, of any user, has a value for a property, `ItemType::save_properties` refuses, before any
write:

| Refused | Error on | Key |
| --- | --- | --- |
| Deleting the property, unless it's a [gallery](#deleting-a-gallery) | `properties` | `errors.property_in_use` |
| Changing its kind | `properties.{i}.kind` | `errors.property_in_use` |
| Changing its entity type | `properties.{i}.entity_type_id` | `errors.property_in_use` |
| Fixing its [precision](#precision-of-a-date), while a date has another one | `properties.{i}.rules.precision` | `errors.property_precision` |
| Fixing that of the dates associated with its entities, the same way | `properties.{i}.link_value.rules.precision` | `errors.property_precision` |

Unchecking **Several values** is refused only while an item has several entities in the property, with
`errors.property_has_several` on `properties.{i}.multiple`. So that no item gets such a value in the meantime,
`item_types::replace_properties` locks the type's row, which saving an item takes a shared lock on.

The Properties dialog refuses them first, in a [refusal dialog](design.md#feedback), with the number of items from
`propertyItemCounts`: “Author can’t be deleted” or “The type of Year can’t change”, then “12 books have a value for
it.”. For **Several values**, the number comes from `severalValuesItemCounts`: “Author can’t be limited to a single
value”, then “3 books have several.”. For a precision, it comes from `dateItemCounts`, which groups the items by the
precisions of their dates, and the dialog says which ones they have (`precisionRefusal`): “The precision of First
published can’t be set to Year”, then “5 books have a more precise date: 3 to the month and 2 to the day.”. Going back
to **Chosen in the form** is never refused. When the server refuses all the same, because items got a value since the
dialog opened, the refusal dialog is titled “The properties can’t be saved”, with the server's message as its
description (`propertiesErrors`, in `resources/js/lib/property-errors.ts`, tells these refusals from the errors that
show under the list). Renaming a property, label or slug, stays allowed, since items hold its id.

### Deleting the values

Unlike the changes above, a property that items use can stop [associating a value](#a-value-for-each-entity) with its
entities, or associate one of another kind or entity type. The values no longer fit, so saving the properties deletes
them, in the items of every user, after a confirmation:

1. When more items have such values than the request accepts, none when it doesn't say, it's refused on
   `link_values.<property id>`, whose message is their number rather than a translation key, and nothing is saved.
2. The page asks, in `DeleteLinkValuesDialog`: “Delete the Role values of Actors?”, with that number. When it already
   knows it, from `linkValueItemCounts`, it asks before the first request. **Cancel** goes back to the unsaved
   properties.
3. **Save and delete** sends the same request with the number that the dialog showed for each of these properties:
   `"delete_values": [{ "property": "<id>", "count": 3 }]`. When more items have such values by then, the request is
   refused again, and the same dialog opens with the new numbers.

The numbers say how many items lose values, not which ones: when one item lost its values and another got some, nothing
is asked again.

`Records::delete_link_values` (`src/models/records.rs`) then turns the links back into plain ids, each entity once, at
the place of its first row. It runs in the transaction that saves the properties, which holds the type's row: no value
can slip in. When no item has a value, nothing is asked. The activity log has one entry, the property's, with the number
of items (`values_deleted`). The properties of entity types follow the same steps, with the numbers of entities in
`linkValueEntityCounts`.

Another label, other rules, or requiring the value, deletes nothing. An item without a value that is now required keeps
its links, and its form asks for the value at its next save. Unchecking **Several values** deletes the values the same
way, once no item has several entities: two rows of the same entity count as several.

### Deleting a gallery

A gallery that items use can be deleted, unlike any other property: its images go with it, those of every user. It's
confirmed like the [values above](#deleting-the-values), with the number of images instead of items:

- the request is refused on `images.<property id>`, whose message is their number, unless `delete_images` accepts at
  least as many: `"delete_images": [{ "property": "<id>", "count": 12 }]`;
- the page asks in `DeleteGalleriesDialog`: “Delete Photos and its images?”. It knows the numbers from
  `galleryImageCounts`.

The values and the images go in the transaction that saves the properties (`PropertyChanges::delete_galleries`), then
[the files](images.md#deleting). The entry of the property in the activity log has the number of items that had some
(`values_deleted`). A shared gallery loses only the images of the type it's removed from.

Its kind can't change while an item has an image in it.

## Validation rules

The [rules of a property](#rules) limit its own values. The validation rules of a type say what its properties require
of each other. `item_types.validation` and `entity_types.validation` are JSON (`jsonb`), a `TypeRules`
(`src/models/type_rules.rs`): a list of rules, whose properties are named by id.

```json
[
    { "rule": "at_least_one", "properties": ["01J…", "01J…"] },
    { "rule": "required_when", "property": "01J…", "is": "filled", "properties": ["01J…"] },
    { "rule": "in_order", "properties": ["01J…", "01J…"] }
]
```

| `rule` | In the dialog | What it asks |
| --- | --- | --- |
| `at_least_one` | **At least one** | One or more of `properties` have a value |
| `required_when` | **Required when** | All of `properties` have a value while `property` meets the condition `is`: `filled`, `empty` or, for a `boolean` only, `yes` or `no` |
| `at_most_one` | **At most one** | No more than one of `properties` has a value |
| `in_order` | **In order** | The first of two `number` properties isn't above the second. Equal, or one left empty, is fine |

- **Having a value** is what **Required** means by it (`is_empty`, in `src/models/values.rs`): `0` and `false` are
  values, and so is a gallery with an image, or a date with only its year. A blank text and an empty list aren't.
- **Every kind fits but `item`,** not even as a condition: deleting an item removes the links to it, so another item
  would break a rule without being edited. A new kind decides it in `PropertyKind::fits_type_rule`, and in
  `fitsTypeRule` for the page.
- **The rules belong to each type,** like `required`, even when they name a [shared property](#shared-properties): only
  the property is shared.
- **A new rule changes no value.** What breaks it stays until the next save of its item or entity.
- **The server and the page both have the rules,** `TypeRules::errors` and `typeRuleErrors`
  (`resources/js/lib/type-rules.ts`). Both run the cases of `tests/fixtures/type-rules.json`: add yours there when you
  change one.

[Items](items.md#rules-between-properties) says how a form applies them.

### Saving them

They have no route of their own: `validation`, beside `properties`, is in the request that replaces the properties and
in the one that creates a type. It names the properties by slug, so a property and a rule that uses it can be new
together. Left out, an existing type keeps its rules; an empty list removes them. `save_properties` resolves them
against the properties once these are saved, in the same transaction, so an error in either saves nothing:

| Refused | Error on | Key |
| --- | --- | --- |
| Less than two properties for `at_least_one` or `at_most_one` | `validation.{i}.properties` | `errors.rule_two_properties` |
| None for `required_when` | The same | `errors.rule_one_property` |
| Anything but two different ones for `in_order` | The same | `errors.rule_two_numbers` |
| An unknown property, one that doesn't fit, one twice, or that of the condition among those it requires | The same | `errors.invalid` |
| No property for the condition | `validation.{i}.property` | `errors.required` |
| A property that the condition doesn't fit | The same | `errors.invalid` |
| The same rule twice, whatever the order of its properties, but for `in_order` | `validation.{i}` | `errors.rule_exists` |
| More than 100 rules | `validation` | `errors.invalid` |

### The dialogs

`TypeRules` (`resources/js/components/types/type-rules.tsx`) is the row under the properties, in the Properties dialog
as in the wizard, once there is a property. It opens the list of the rules, and `RuleDialog` one of them, with the
checks above. The form of the properties holds the rules (`RuleDraft`), named by the keys of the properties' rows, so
they survive a renamed slug, and sends them with `ruleFields`. `ruleText` and `RuleSentence` (`rule-sentence.tsx`) write
a rule as a sentence. In French, none of them agrees with a label, whose gender is unknown.

### When the properties of a rule change

A property that is deleted, or whose new kind no longer fits, leaves the rules when the properties are saved, in the
same update as the header's (`TypeRules::keeping`). A rule left with too few properties goes, and so does one whose
condition no longer has its property, or that became the same as another. Nothing is refused. A shared property does the
same in every type that uses it, and starting or stopping the sharing changes no rule, since the property keeps its id.

The page does the same (`keptRules`): the row and the list show what saving keeps. The notice under the list says what
it takes away, and the dialog of a shared property names the types whose rules it leaves (`typesLosingRules`). A
property that was never saved takes its rules with it at once.

### Activity log

`validation` is in the `log_only` of both types: a change is an `updated` entry of the type, shown as “Validation rules
changed” (`activity.validation_changed`).

## Filterable

**Filterable** says whether the [lists](items.md#filters) have a filter for a property. Its default depends on the kind
(`PropertyKind::filterable_by_default`, and `filterableByDefault` in `resources/js/lib/property-filters.ts`):

| Kind | Filterable |
| --- | --- |
| `text`, `number`, `boolean`, `date`, `entity` | Yes |
| `long_text`, `url`, `gallery` | No, but it can be |
| `item` | Never (`PropertyKind::fits_filter`, and `canBeFilterable`) |

The filter of a `url` or a `gallery` only finds the [empty or the filled ones](items.md#filters).

In the dialog, another kind sets the checkbox to its own default, unless the administrator has changed the checkbox
since the dialog opened. The server refuses anything but a boolean with `errors.invalid`. When a request leaves
`filterable` out, `check_rules` (`src/models/property.rs`) gives it the default of the kind, for a property that exists
too.

Changing it deletes nothing: the property stays in the forms, the header and the card, with its values.

## Default filter

A filterable property of kind `number` or `date` has a **Default filter**: whether its [filter](items.md#filters) starts
as **Exactly**, one value, or **Between**, from one to another. It suits what the property holds: a year is looked for
by range, a number of players by value. Users can switch to the other one; once they enter a value, the address holds
which.

`default_filter` is refused with `errors.invalid` when it's neither, and is `exactly` when a request leaves it out.
`check_rules` resets it to `exactly` for the other kinds. A property that is no longer filterable keeps it, though
the dialog hides it: the choice is back once the property is filterable again.

## Sortable

**Sortable** says whether the [lists](items.md#sort-order) can be sorted by a property. It's unchecked until an
administrator checks it, whatever the kind, and `false` when a request leaves it out:

| Kind | Sortable |
| --- | --- |
| `text`, `number`, `boolean`, `date` | When checked |
| `entity` | When checked, but never with **Several values**, which have no single title to sort by |
| `long_text`, `url`, `gallery`, `item` | Never |

A property that can't be sortable has no checkbox (`canBeSortable`, in `resources/js/lib/property-filters.ts`), and
`check_rules` makes it `false` whatever the request says (`PropertyKind::fits_sort`). So a property that starts to link
to several entities loses it. The lists sorted by it go back to their first order.

## Shared properties

A shared property is defined once, for any item type to use, like the **Year** of books, records and films. Its section
is under the types, on the same page; entity types share none.

| Common to every type that uses it | Each type's own |
| --- | --- |
| The label, the slug, the kind and its entity type or its item types, **Several values**, **Two-way** and the label the other way, the value for each entity, the rules, **Filterable**, the default filter, **Sortable** | **Required**, the order, the place in the header and on the card |

Each type that uses it has a row in `item_type_properties`, with its own id and **a copy of what is common**. Items,
headers and layouts only know that id, so sharing a property, adding it to a type or no longer sharing it rewrites none
of them, and whatever reads a type's properties doesn't know the difference. The copies stay right because only
`actions::shared_properties` and `ItemType::save_properties` write them, from the shared property, under
[locks](#locks).

A new common setting goes wherever `rules` is:

- a column of `shared_properties` and `item_type_properties`, with a field and a `log_only` entry in `SharedProperty`
  and `ItemTypeProperty`;
- a field of `PropertyFields`, and its line in `PropertyFields::copy`, `ItemTypeProperty::save_fields` and
  `ItemTypeProperty::add`;
- on the page, the `Property` type, `sharedPartOf` (`resources/js/lib/shared-properties.ts`), the property dialog, its
  `commonUnchanged` included, and the `fieldLabels` of the activity log.

### In a type's form

For a shared property, the requests that [create a type](#creating-a-type) and [replace its
properties](#editing-a-type) send only what is the type's own:

```json
{ "id": "01J…", "shared_property_id": "01J…", "required": false }
```

`SharedProperty::fill` adds the rest, and ignores what the form sends of it, so a form opened before a change can't undo
it. Without an `id`, the type starts using the property. On any other property, `"share": true` (**Share with other item
types**) makes a shared property of it, which only this type uses at first. Properties of other types with the same
label stay as they are. The [activity log](activity-log.md) has the new shared property, and the change of the type's
own.

| Refused | Error on | Key |
| --- | --- | --- |
| A slug that another property of the type has | `properties.{i}.slug` | `errors.slug_taken_in`, with the type's name |
| A property that is no longer shared | `properties.{i}.shared_property_id` | `errors.property_not_shared` |

Taking it out of a type follows the rules of any property: [refused while items use
it](#when-items-use-a-property), and the header may [refuse it too](#when-properties-change). The other types keep it.

### Changing it for every type

The dialog of a shared property saves what is common at once, on its own route, even when it opens from a type's form;
**Required** stays in that form until it is saved. A note names the types that change with it. The request holds the
common part under `property`, and `actions::shared_properties::update` checks the items and the header of every type
that uses it. Its messages name the types that refuse:

| Refused | Error on | Key |
| --- | --- | --- |
| A slug that another property of one of the types has | `property.slug` | `errors.slug_taken_in` |
| Another kind or entity type, while items have a value for it | `property.kind`, `property.entity_type_id` | `errors.shared_property_in_use` |
| A single value, while an item has several | `property.multiple` | `errors.shared_property_has_several` |
| A precision, while an item has a date with another one | `property.rules.precision`, `property.link_value.rules.precision` | `errors.shared_property_precision` |
| A kind that fits no title, for the whole title of a template | `property.kind` | `errors.shared_property_is_title` |

The dialog refuses a precision first, as [for a type's own properties](#when-items-use-a-property), with the number of
items of every type.

What no longer fits leaves the headers, the sort titles, the cards and the [validation
rules](#when-the-properties-of-a-rule-change), as when a type's own [properties
change](#when-properties-change); the dialog gives notice first. A change that would [delete the values of
entities](#deleting-the-values) is refused on `link_values`, with the number of items of every type, unless the request
accepts at least as many, like `"delete_values": 3`.

### Deleting it, or no longer sharing it

- **Deleting** is refused on `shared_property` while a type uses it (`errors.shared_property_used`).
- **Stop sharing** (`stop_sharing`) clears `shared_property_id` in every type, then deletes the shared property. Each
  type has its copy already, so nothing else changes. A [two-way property](#two-way-properties) becomes one-way, and is
  refused while it links items.

An entity type that a shared property links to [can't be deleted](entity-types.md#deleting-a-type), even when no type
uses the property.

### Locks

Every transaction takes its locks in the same order, so that none blocks another: the shared properties, by id, then the
item types, by id (`ItemType::hold`), then the [entity types, the entities and the items](entity-types.md#locks).

- **A change of a shared property** locks it, every type that uses it, and those it links to. Its own lock is a `FOR NO
  KEY UPDATE` (`SharedProperty::lock`): the foreign key of a [link between items](items.md#links-to-other-items) would
  wait for a `FOR UPDATE`, while the change waits for the item types.
- **A type's save** takes a shared lock on the shared properties it names (`SharedProperty::hold`) before it locks the
  type, so none changes or goes meanwhile, and locks the types that its properties link to.
- **Deleting a type, reordering the types** and [merging two entities](entities.md#merging-two-entities) lock them all
  (`ItemType::lock_all`).
- **Saving or deleting an item** shares them all (`item_links::hold_types`), since its links reach items of any type.

## Deleting a type

`actions::item_types::delete` deletes, in one transaction, the type's properties one by one, so that the activity log
records each, then the type, whose items go with it by the foreign key's cascade, every user's. It counts the items
first, so the type's `deleted` entry gives their number in its `items` property. The files of their images go once it
commits (see [images](images.md#deleting)). The confirmation says how many go, from `items_count`,
like “Its properties and its 12 books will be deleted too. This can’t be undone.”; without items, “Its properties will
be deleted too.”

The links to its items go with them, in the items of the other types. The confirmation says how many lose one, from
`losingLinkCounts` (`ItemLink::losing_with_types`), and the activity log has no entry for them. The type also leaves
**Item types** in the [properties that name it](#properties-that-link-to-items) among others (`stop_linking_to`), each
with an `updated` entry. When a property would then link to nothing, the deletion is refused on `item_type`:

| It's the only type of | Key |
| --- | --- |
| A property of another type | `errors.item_type_in_use`, with the names of these types |
| A shared property that no type uses | `errors.item_type_in_shared_property`, with its label |

A shared property that only the deleted type uses, and that links to it alone, goes with it.

The page refuses it first, in a [refusal dialog](design.md#feedback), as it has every property.

## Header

The header says how an item presents itself, at the top of its page, in a list or in a picker: a title, and an
optional subtitle, built from its property values. It is an ordered list of **templates**, and an item uses the first
one whose properties all have a value (see [rendering](#rendering)).

### Shape

`item_types.header` is JSON (`jsonb`), a `Header` (`src/models/header.rs`), with properties
referenced by id, which stays the same when a property's slug is renamed:

```json
{
  "subtitle_position": "below",
  "templates": [
    {
      "title": [{ "property": "01J…", "prefix": "", "suffix": "", "secondary": false, "fields": [] }],
      "subtitle": [
        {
          "property": "01J…",
          "prefix": "",
          "suffix": "",
          "secondary": false,
          "fields": [
            { "property": "01J…", "prefix": "", "suffix": "", "secondary": false },
            { "property": "01J…", "prefix": "· ", "suffix": "", "secondary": true }
          ]
        },
        { "property": "01J…", "prefix": "(", "suffix": ")", "secondary": true, "fields": [] }
      ]
    }
  ]
}
```

| Key | What |
| --- | --- |
| `subtitle_position` | `below` or `above`: where the subtitle shows, for the whole type. It only changes the order of the zones, in the editor and the result |
| `templates` | In order of preference. Empty when no property can be the title |
| `title`, `subtitle` | The zones of a template: entries in order. The title needs at least one, the subtitle may have none |
| `property` | The property's id; its slug in requests |
| `prefix`, `suffix` | Shown around the value, kept exactly as typed, spaces included. Empty by default. They belong to the entry, so the same property can have other ones in another zone or template |
| `secondary` | Whether the value shows smaller and paler, affixes included: the **Display** choice, **Normal** or **Secondary**. `false` when it's missing, as in a header stored before the choice existed, so no migration adds it. It belongs to the entry too |
| `fields` | For a property that links to entities, [what shows of each one](#fields-of-an-entity). Empty, or missing as in an older header, it's the entity's title |

The page receives it as is, in `itemTypes[].header` (the `TypeHeader` type in `resources/js/types/index.ts`). The
requests, `POST /item-types` and `PUT /item-types/{item_type}/header`, use the same shape with slugs (`HeaderFields`),
which `HeaderFields::resolve` validates and turns into ids in the transaction. The properties in `fields` are the
exception: they belong to an entity type that already exists, so requests name them by id.

### Fields of an entity

By default, a property that links to entities shows their titles. With `fields`, it shows the properties chosen among
those of its entity type, in order, like an author's name and nationality: “Frank Herbert · American”. Each field
(`EntityField`, in `src/models/entity_field.rs`) has its own `prefix`, `suffix` and `secondary`, and shows only when the
entity has a value for it.

- **What can be a field:** a `text`, a `number` or a `date`, as in a title. Fields go one level deep: they never show
  the entities that an entity links to.
- **The entry's own `prefix` and `suffix`** go once around all its entities. Its `secondary` doesn't apply, and is
  stored as `false`: the display is each field's.
- **Fields never decide which template is used.** An entity whose fields are all empty shows its title.

The [values associated with the entities](#a-value-for-each-entity) can't be fields. The header and the card of an
entity type have `fields` too, like a publisher's country and its continent: “United Kingdom · Europe”.

The [card](#card-layout) has fields of its own, with the same rules and the same editor: `FieldChoices` says which
properties an entity type offers and checks the `fields` of a request, and `EntityFieldsEditor`
(`resources/js/components/types/entity-fields-editor.tsx`) edits a list of them. Neither depends on where the list is
stored, so another place that shows entities can use them too. On the page, `fieldChoices`
(`resources/js/lib/entity-fields.ts`) has the same rule.

### Eligible properties

Only short values fit a title or a subtitle:

| Kind | Title / subtitle |
| --- | --- |
| `text` | yes |
| `number` | yes |
| `date` | yes, [in words](#precision-of-a-date) |
| `entity` | yes: the titles of the entities, or their [fields](#fields-of-an-entity), separated by commas |
| `long_text` | no (too long) |
| `boolean` | no |
| `url` | no: a link can’t be opened from there |
| `gallery` | no |
| `item` | no |

`PropertyKind::fits_header` holds the rule on the server, and `fitsHeader` in `resources/js/lib/item-header.ts`
in the interface. A new property kind states its eligibility when it is introduced: add its row here, its case to
both functions, and its answer to the **Title and subtitle** column of the help's
[property types](help/en/property-kinds.md).

### Validation

The server checks the header at creation and when it is replaced. It first leaves out the templates without any
property, without an error (`HeaderFields::resolve`), and the page does the same before it sends them
(`withoutEmptyTemplates`), so that the errors count the same templates on both sides:

| Refused | Error on | Key |
| --- | --- | --- |
| A `subtitle_position` other than `below` or `above` | `header.subtitle_position` | `errors.invalid` |
| No template left, when the type has an eligible property | `header.templates` | `errors.header_templates_required` |
| A template with a subtitle but no title | `header.templates.{i}.title` | `errors.header_title_required` |
| An unknown or ineligible property | `header.templates.{i}.{title\|subtitle}.{j}.property` | `errors.invalid` |
| A property twice in one template, title and subtitle together (on the second one) | The same | `errors.header_property_twice` |
| A prefix or a suffix over 20 characters | `….prefix`, `….suffix` | `errors.too_long` |
| A field that isn't a property its entity type [offers](#fields-of-an-entity), or any field on a property that links to no entity | `….fields.{k}.property` | `errors.invalid` |
| A field twice in one entry (on the second one) | The same | `errors.entity_field_twice` |
| A field's prefix or suffix over 20 characters | `….fields.{k}.prefix`, `….fields.{k}.suffix` | `errors.too_long` |
| More than 100 templates | `header.templates` | `errors.invalid` |

A property may appear in several templates. A missing prefix or suffix is an empty one. Affixes keep their spaces
because `src/app.rs` exempts `header.*.prefix` and `header.*.suffix`, those of the fields included, from `TrimStrings`
and `ConvertEmptyStringsToNull` (`::except`); a new input that needs its spaces goes in that list.

### Rendering

`resources/js/lib/item-header.ts` holds the rendering and the fallback generator, shared by the header preview, the item
cards of **My collection** (see [items](items.md#the-page)) and the [entities](entities.md#the-page-of-a-type), so they
always agree. Its Vitest unit tests run with `ddev npm test`. The server renders titles and subtitles too, to sort the
lists: a change of these rules also goes in `Header::heading` (see [the title of an entity](entities.md#the-title)).

- **Selection.** Templates are tried in order. A template is usable only when every property in its title and its
  subtitle has a value; the first usable one is rendered. When none is, the item shows “Untitled {singular}”
  (`header.untitled`), never a partial result: the singular is lowercased unless it starts with an acronym
  (`lowercaseName` in `resources/js/lib/text.ts`, so “Untitled DVD”), and the whole text is capitalized (`untitled()`
  in `resources/js/lib/item-header.ts`), like “Untitled book” and « Livre sans titre ». A required property always
  has a value, so a template made only of required ones is always usable.
- **Zones.** A zone renders its entries in order, each as prefix, value, suffix. A rendered template has no empty
  value, so an affix never shows without its value.
- **Entities.** `renderHeader` knows nothing of links: the page turns the ids into entities first, each with its name
  and its values (`withTitles`, in `resources/js/lib/entity-links.ts`). Each shows its [fields](#fields-of-an-entity)
  that have a value, joined like the entries of a zone, or its title when none has. Commas separate the entities, like
  “Terry Pratchett, Neil Gaiman”, and the entry's affixes go around the whole. The [values associated with
  them](#a-value-for-each-entity) aren't in it, and an entity on several rows is there once.
- **Display.** `renderHeader` returns the title and the subtitle as segments, `{ text, secondary }`: one for each run of
  text with the same display within an entry, one for each space between entries, and one that names each entity. That
  one also has the `entity`, its id and its property, so that a page can make it a
  [link](items.md#the-entities-of-a-card): the first segment of the entity that isn't secondary, or else its first. An
  entity's title, the commas and the affixes of the entry are normal when it has fields. `HeaderText`
  (`resources/js/components/header-text.tsx`) formats them, on the cards, in the lists of entities and in the editor's
  preview and examples; its look is in the [design rules](design.md#cards-and-headings). Where a title is plain text,
  like a dialog's title, a picker's option or a toast, `plainText` joins them. The server only makes plain text, so
  `Header::heading` ignores `secondary`.
- **Joining.** There is no separator setting. A single space goes between two entries, unless the joint already has
  one: the previous entry ends with a space, or the next one starts with one. Nothing goes before the first entry or
  after the last. Two values never touch, and never get two spaces between them. Any other punctuation goes in the
  affixes:

  | Subtitle | Result |
  | --- | --- |
  | Author, Year with prefix `(` and suffix `)` | Frank Herbert (1965) |
  | Author, Year with prefix ` (`, which starts with a space | Frank Herbert (1965) |
  | Author with suffix `,`, Year | Frank Herbert, 1965 |
  | Author, Year with prefix `· ` | Frank Herbert · 1965 |
  | Series, Volume with prefix `Vol. ` | Dune Vol. 3 |

- **Position.** The subtitle shows below the title, or above it with `subtitle_position: "above"`.

The dialog's description says what the header is for (`item_types.header_description`), under the step in the wizard and
alone in the edit dialog. **Preview**, at the right of **Templates**, opens the preview in a dialog over the editor
(`header-preview.tsx`): it renders a sample item, with the example values of the [layout's preview](#the-layout-step),
and names the template it uses. Its **Simulate empty** checkboxes empty optional properties, to show the fallbacks at
work; the editor keeps what they empty, so reopening the preview shows the same case.

A zone's **Add a property** menu lists, by name, only what the zone can add: the eligible properties the template
doesn't use yet, in either zone (`addableProperties`). With none left, the button is disabled. A zone has no other
limit: since a property appears once per template, it holds at most the type's eligible properties.

The sliders button of an entry opens its prefix, its suffix and its display (`DisplayField`), with an example of the
zone as it will look. The label of a secondary entry is smaller and paler in the zone too. For a property that links to
entities, it opens on the fields (`EntityFieldsEditor`), one row each, reordered by dragging: the property, its prefix,
its suffix, a button for its display and its ×. **Add a field** lists only what can still be added. The affixes of the
entry follow, under “Around all the authors”, or “Around the value” for a property with a single one. The entry's
display shows only without fields, and the first field added takes it.

An entry is dragged by its grip within its zone, or into the template's other zone, affixes, display and fields
included. Both zones of a template share one `DragDropProvider`, with the entries in a group per zone and each zone a
droppable named after it, so an empty zone takes a drop too, and a drop on a zone's free space puts the entry at its
end; `regroup` (`resources/js/lib/reorder.ts`) applies each move as the entry goes. While an entry is in the zone it
didn't start in (`zoneEntered`), that zone's border turns solid. A move stays within its template: a pointer released
outside the template's card, or a canceled drag, puts the template back as it was (`keepsDrop`). A keyboard drag only
goes from one of the template's targets to another, so it is never put back unless canceled. The grip is greyed out only
when the template has a single entry, both zones together.

### Default and Generate fallbacks

**Generate fallbacks**, on a template, inserts right after it the variants without some of its optional properties, from
the most complete to the simplest, with their affixes and display. It skips a variant with an empty title, and one
identical to an existing template, and stops at the 100-template limit (`maxTemplates`). Two templates are **identical**
when their title entries and their subtitle entries are the same, in the same order, comparing the property, the prefix,
the suffix, the display and the fields.

The default, which step 3 opens on, is one template whose title is the first required `text` property, otherwise the
first `text`, otherwise the first `number`, otherwise the first `entity`, otherwise the first `date`, without affixes or
subtitle, followed by its generated fallbacks if any. Its subtitle position is `below`. With no eligible property, it
has no template, and items show “Untitled {singular}”.

When the last template has an optional property, some items may use no template: the step warns about it.

### When properties change

Saving the properties of an existing type (`item_types::replace_properties`, through `ItemType::save_properties`)
reconciles the header in the same transaction. For each property deleted, or whose kind is no longer eligible:

- if removing it would leave a template without a title, the save is refused, with
  `errors.header_title_emptied` on `properties`, and nothing is saved;
- otherwise its entries leave every template, then identical templates are merged (the first is kept), and the type
  is updated through its model, so the activity log records the new header.

`Header::keep_only` does both. When a property links to another entity type, or to none anymore, it also empties its
[fields](#fields-of-an-entity), without refusing anything: the new entities show their titles until an administrator
chooses again. Fields leave the headers from the other side too, when an [entity type
changes](entity-types.md#properties-shown-by-other-types).

The Properties dialog warns before the server does. It refuses the deletion or the new kind in a [refusal
dialog](design.md#feedback), naming the templates whose whole title it is, and it gives notice, before saving, of the
templates a property will leave, of the ones that will merge and of the fields that no longer fit. A refusal from the
server shows in the same dialog. A renamed property, label or slug, changes nothing, since the header holds its id. A
header without templates stays as it is.

The sort title [loses these properties too](#when-its-properties-change), but never refuses a change.

### Activity log

`header` is in `ItemType`'s `log_only`: any change to it, from the **Header** dialog or a properties save, is an
`updated` entry of the type. At creation, the `created` entry holds the header, already resolved to property ids
(see [creating a type](#creating-a-type)). The [activity log](activity-log.md) page shows the change as “Header
changed” (`activity.header_changed`) rather than its JSON.

## Sort title

The sort title says what the lists sort by in the [order of titles](items.md#sort-order), when it isn't the title, then
the subtitle, of the header: the volumes of a series can follow each other by series and number, even when their cards
show only the title of the volume. No card shows it. The wizard doesn't mention it: a new type has none.

### Lines

`item_types.sort_title` is JSON (`jsonb`), a `SortTitle` (`src/models/sort_title.rs`): a list of lines, each a list of
property ids. `PUT …/sort-title` sends the slugs in the same shape:

```json
{ "sort_title": [["series", "volume"], ["title"], ["year"]] }
```

The first line sorts, and each of the next ones decides between what is still equal. A line counts only when all its
properties have a value; otherwise, it's skipped:

| Book | Sorts by |
| --- | --- |
| A series and a volume | Series, volume, title, year |
| A series without a volume, or neither | Title, year |

When no line is complete, the title then the subtitle apply. An entity counts by its own sort title. [Sort
title](items.md#sort-title), in Items, says how the result is stored and compared.

### Fitting properties

`text`, `number`, `boolean` and `date` properties fit, and so does an `entity` one, but not with **Several values** nor
when it links to its [own type](entity-types.md#properties-that-link-to-entities). **Sortable** doesn't have to be
checked. A new kind decides it in `PropertyKind::fits_sort_title`, and in `fitsSortTitle`
(`resources/js/lib/sort-title.ts`) for the page.

The lines without a property are left out, without an error, by the page and by the server. When none is left, the type
goes back to `NULL`. Then:

| Refused | Error on | Key |
| --- | --- | --- |
| An unknown property, or one that doesn't fit | `sort_title.{i}.{j}` | `errors.invalid` |
| A property that links to its own type | The same | `errors.sort_title_own_type` |
| A property twice, on any line (on the second one) | The same | `errors.sort_title_property_twice` |
| A property whose entities [need this type's sort title](entity-types.md#properties-that-link-to-entities), for entity types only | The same | `errors.sort_title_loop` |
| More than 100 lines | `sort_title` | `errors.invalid` |

### The Sort title dialog

`SortTitleEditor` (`resources/js/components/types/sort-title-editor.tsx`) offers **Title, then subtitle** or **Custom**.
The first time, **Custom** starts with the properties of the first template of the header that fit, each on its line
(`defaultLines`). Lines are dragged to reorder them, and a property within its line or to another, as in the
[header](#rendering): the lines share one `DragDropProvider`, where lines and properties are two types that only accept
their own.

**Save** compares what it would store with what is stored: an empty line alone isn't a change.

### When its properties change

A deleted property, or one that no longer fits, leaves its line when the properties are saved, in the same update as the
header's (`SortTitle::keeping`). A line left empty goes, and the default comes back when none is left. Nothing is
refused: the Properties dialog gives notice first, with those of the header. A shared property does the same in every
type that uses it.

### Activity log

`sort_title` is in `ItemType`'s `log_only`: a change is an `updated` entry of the type, shown as “Sort title changed”
(`activity.sort_title_changed`). The items that it moves get none.

## Card layout

The card layout says which properties an item's card shows under its header, on **My collection**, and where: two
columns side by side, **left** and **right**, then a **wide** area across the card. A property in no area is in
**Available properties** and isn't on the card, though the header still shows it if a template uses it. A property in an
area always shows there when it has a value, even when the header shows it too: to keep a property only in the header,
leave it available. A property that links to entities can show [fields](#fields-of-an-entity) of each one there, like
the city of a publisher: “Gollancz · London”. How a card renders it is in [items](items.md#the-page).

### Shape

`item_types.layout` is JSON (`jsonb`), an `Option<ItemTypeLayout>` (`src/models/layout.rs`), with properties
referenced by id, like the header:

```json
{
  "left": ["01J…"],
  "right": ["01J…"],
  "wide": ["01J…"],
  "fields": {
    "01J…": [
      { "property": "01J…", "prefix": "", "suffix": "", "secondary": false },
      { "property": "01J…", "prefix": "· ", "suffix": "", "secondary": true }
    ]
  }
}
```

`fields` holds what the card shows of each entity, by the id of its placed property, in the same shape as [in the
header](#fields-of-an-entity). The two are independent. A property that isn't there shows the entities' titles. A layout
stored before `fields` existed has none, so no migration adds it.

Only placed properties are stored: **Available properties** is every other property, in the type's order. So a new
property is available without writing anything, and reordering the properties orders **Available properties** without
moving the placed ones. A layout with nothing placed is stored as `NULL`, and a type with `NULL` shows nothing under its
items' header. The page receives it as is, in `itemTypes[].layout` (the `ItemLayout` type in
`resources/js/types/index.ts`).

### Validation

The requests, `POST /item-types` and `PUT /item-types/{item_type}/layout`, send the same shape with slugs
(`LayoutFields`), which `LayoutFields::resolve` validates and turns into ids in the transaction. A missing area is an
empty one. Every kind of property can be placed, long texts and yes/no included, but a gallery only in the `wide` area,
since it needs the width of the card. The keys of `fields` are slugs too, but the properties in its lists are named by
id, as in the header. Their affixes keep their spaces the same way: `src/app.rs` exempts `layout.fields.*.prefix` and
`layout.fields.*.suffix` too.

| Refused | Error on | Key |
| --- | --- | --- |
| No `layout`, or an empty object, on `PUT …/layout` | `layout` | `errors.required` |
| A slug that isn't a property of the type | `layout.{area}.{i}` | `errors.invalid` |
| A property already placed, in the same area or another one (on the second one) | The same | `errors.layout_property_twice` |
| A gallery in the `left` or the `right` column | The same | `errors.layout_gallery_column` |
| More than 100 properties in an area | `layout.{area}` | `errors.invalid` |
| Fields for a property that isn't on the card | `layout.fields.{slug}` | `errors.invalid` |
| A field that the header would [refuse](#validation) | `layout.fields.{slug}.{k}.…` | As in the header |

### When properties change

`ItemType::save_properties` drops the deleted properties from the layout, in the same update as the header's changes, so
that one save makes one entry in the activity log; a layout left with nothing placed becomes `NULL`. A property whose
kind changes stays where it is, unless it becomes a gallery in a column, which it leaves, and a renamed one too, since
the layout holds its id. A new property is in no area, so it is available.

The fields follow the header's rules (`ItemTypeLayout::keeping`): a deleted property loses them, and so does one that
links to another entity type, or to none anymore. The Properties dialog gives notice of the latter before saving. When
an [entity type changes](entity-types.md#properties-shown-by-other-types), the fields it no longer offers leave the
layouts too.

### The Layout step

The **Layout** step (`layout-editor.tsx`, in `resources/js/components/types/`) shows **Available properties**
first, then a card: a strip standing for the header, then the two columns side by side, and the wide area below, even on
a phone. The areas have no visible names, but each list has an accessible one (Available properties, Left column,
Right column, Wide area). Each property is a chip with its grip, its kind's icon and its label.

Once it is on the card, a property that links to entities also has a sliders button (`ChipSettings`, in
`chip-controls.tsx`, shared with the header editor). It opens the same `EntityFieldsEditor` as in the header, then an
example. Moving the property to another area keeps its fields. In **Available properties**, the button goes: the step
remembers the fields, in case the property comes back, but `layoutFields` leaves them out of the request.

The properties move with dnd-kit, by mouse, touch or keyboard: each list is a sortable group, and a droppable too, so a
property can be dropped in an empty one. While a property is dragged, the step moves it in a copy of the lists
(`onDragOver`), keeping **Available properties** in the type's order (`settleBoard`); the copy becomes the layout once
it is dropped, and Escape puts everything back without closing the dialog around the step
([Reordering](design.md#lists)).

With the keyboard, dnd-kit moves a property to the closest list or property in the arrow's direction, among those the
`moves` of its [family](entity-types.md#the-interface) allow from the list it is in: up and down within a list, then to
the list above or below; left and right between the two columns. Without that rule, the wide area, closer than the right
column, would take the right arrow. A gallery doesn't fit in the columns (`fitsArea`): neither the pointer nor the keys
drop it there, and the keys go past them (`reachable`). In an area, each property's row spans the area, for the same
reason.

A property placed in an area is as wide as the area: its chip spans the row, so a long label is truncated only at the
end of it. In **Available properties**, the chips stay compact and wrap. While a property is dragged, its chip keeps
that compact size, and its drop position shows as a dashed outline: dnd-kit leaves a copy of the row in the list, hidden
by default, which the step shows as that outline (`data-dnd-placeholder`). dnd-kit sizes the dragged row to that copy,
keeping the pointer at the same fraction of its width; during a drag by pointer, the chip moves along the row by the
same amount (`--hold-offset`), so it stays where the pointer took hold of it.

dnd-kit's announcements are replaced by translated ones that name the property and the list (`layout.picked_up`,
`layout.moved`, `layout.dropped`, `layout.canceled`, with `item_types.layout_instructions` for screen readers); that is
why `@dnd-kit/dom` and `@dnd-kit/abstract` are direct dependencies.

**Preview**, at the right of **Card**, opens a card with example values in a dialog over the step
(`layout-preview.tsx`), with the same component as **My collection** (`ItemCardContent`), and the grey rectangle of an
item without an [image](images.md): a type has no say in it. The examples, for both previews, the header's and the
layout's, come from `sampleValues`, with `itemExamples` (`resources/js/lib/sample-values.ts`): the nth property of a
kind gets the nth example of that kind, after the demo data's Dune: Frank Herbert then Chilton Books for the entities,
Dune's summary for a long text, Yes for a yes/no, August 1, 1965 for a date, cut to its
[precision](#precision-of-a-date), and a page of `example.com` for a web address. A gallery has six grey tiles, enough
to show the one that counts the others. A text with a [format](#formats) gets a number in it instead. An entity has
example values for its [fields](#fields-of-an-entity), like American for an author's nationality (`sampleTitleValues`).
On the card, a property that [associates a value](#a-value-for-each-entity) with its entities also has one in
parentheses, like the role Paul Atreides (`withCardValues`).

The rules of the layout (Available properties, keeping the layout in step with the properties, what a card shows) are in
`resources/js/lib/item-layout.ts`, with their Vitest tests.

### Activity log

`layout` is in `ItemType`'s `log_only`, like `header`: a change from the **Layout** dialog, or a change of the
properties of the item type or of an entity type that drops a property or a field from it, is an `updated` entry of the
type, and the `created` entry holds the layout resolved to ids. The [activity log](activity-log.md) page shows the
change as “Layout changed” (`activity.layout_changed`).
