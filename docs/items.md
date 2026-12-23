# Items

An item is one thing of a user's collection, like a particular book: a value for some of the properties of its [item
type](item-types.md), and an optional [image](images.md). Every signed-in user adds, copies, edits and deletes their own
items on **My collection** (`/`, or `/collection/{slug}` for those of one type), with a form built from the properties
of the type, and reads the [history](#history) of each. Nobody else sees or changes them; administrators read what
happens to them in the [activity log](activity-log.md).

## Data

`items` (`app::models::Item`, in `src/models/item.rs` with `ItemFactory` and `ItemPolicy`):

| Column | What |
| --- | --- |
| `id` | A ULID, like an item type's |
| `user_id` | Its owner. Cascades on delete; not sent to the page |
| `item_type_id` | Its type, which never changes. Cascades on delete: deleting a type deletes its items, every user's (see [what item types do with items](#what-item-types-do-with-items)) |
| `values` | JSONB, required: the values, keyed by **property id** (`PropertyValues`, in `src/models/values.rs`) |
| `image` | JSONB, nullable: its [image](images.md#data), whose files are on the disk |
| `created_at`, `updated_at` | Timestamps. The list sorts by `created_at`, then `id`, descending (`Item::of`); `(user_id, created_at)` is indexed |

`values` is keyed by property id, like the type's [header](item-types.md#header), so renaming a property, or its slug,
changes nothing:

```json
{ "01J…": "Dune", "01J…": 1965, "01J…": true }
```

An empty value is left out: `null`, a text of nothing but spaces, and a yes/no left **Not set**. `0` and `false` are
values, as in `hasValue`, in `resources/js/lib/item-header.ts`. A number is a JSON integer, a yes/no a JSON boolean, a
text and a long text a string, and a web address [an object](#web-addresses). Links to entities are a list of ids, even
for a single one, in the order they were chosen: `{ "01J…": ["01J…", "01J…"] }`; an empty list is an empty value. When
the property [associates a value](item-types.md#a-value-for-each-entity) with each, they are objects instead: see [the
value of a link](#the-value-of-a-link). A GIN index on `values` finds the items that [use an
entity](#the-items-of-an-entity).

## Routes

| Action | Route | Handler |
| --- | --- | --- |
| A page of the user's items, of every type, or only [those of an entity](#the-items-of-an-entity) with `?entity=` | `GET /` | `collection::show` |
| A page of the user's items of one type, by the type's slug | `GET /collection/{item_type}` | `collection_types::show` |
| Add an item | `POST /items` | `items::store` |
| Replace its values, and its image if asked | `PUT /items/{item}` | `items::update` |
| Delete it | `DELETE /items/{item}` | `items::destroy` |
| Show its history | `GET /items/{item}/history` | `item_histories::show` (see [history](#history)) |
| Show its image, reduced | `GET /items/{item}/images/{image}/{width}` | `item_images::show` (see [images](images.md#showing)) |

Both pages render `Collection` (`collection::render`) with:

- `items`, a page of 30 of the user's items, newest first (`Item::of`, a paginator), with the type, the
  [filters](#filters) and the [entity](#the-items-of-an-entity) as conditions of the query. Without `page`, it is the
  first page; a page past the last one redirects to the last one, on the same route;
- `filters`, those of the address that apply, by the slug of their property; empty on `/`;
- `itemTypeId`, the id of the page's type, or `null` on `/`. An unknown slug answers `404`;
- `entity`, the entity whose items `/?entity=` shows, or `null`;
- `itemTypes`, every type in its order with its properties and header (`ItemType::ordered`). Every signed-in user gets
  them, not only those with `manage item types`: they need them to add items;
- `entityTypes`, the entity types with their properties and header, for the [links to entities](#links-to-entities);
- `linkedEntities`, the entities that the items of the page link to, or have as the value of a link, by id
  (`Entity::linked_to`, one query for the page). Each has its `title`, `null` when it's untitled, and in `values` only
  the properties that a header or a card layout shows as [fields](item-types.md#fields-of-an-entity). The entities that
  the filters look for, and `entity`, are there too, for the page to name them.

`POST /items` takes `item_type_id` and `values`; an unknown type is refused on `item_type_id` (`errors.invalid`).
`PUT /items/{item}` takes `values`, and replaces them all: a value left out is removed. Both also take `accept_format`,
the values to [save despite their format](#saving-despite-the-format), and `image`, a file. `POST` also takes
`copy_image_from`, and `PUT` `remove_image` (see [saving an image](images.md#saving)). Another user's item answers `403`
(`ItemPolicy::manage`), but `404` for its [history](#history).

Adding, a copy included, redirects to the first page of the list the form was opened from, without its filters, so the
new item is there: the page of its type when the request comes from there, by its `Referer`, `/` otherwise. Editing and
deleting redirect back to the page the user was on (`Redirect::back`); when deleting its only item makes that page
disappear, the list then leads to its last one. The filters stay, so an edited item that no longer matches them leaves
the list.

The handlers stay lean; `src/actions/items.rs` loads the type with its properties, checks the values, makes the files of
the image and writes, in one transaction. An edit or a deletion locks the item's row first.

## Copying an item

**Copy**, on a card, opens the form of a new item with the values and the image of the original: `ValuesDialog` gets it
as `original` in its target, rather than as the `record` to edit, and says “Copied from Dune.” under its title. There is
no route for it, since nothing is created before **Add**, which sends the usual `POST /items`:

- **The values** start as those of the original: its web addresses with their texts, its
  [entities](#links-to-entities) with what is associated with them. They are checked like any new ones: one that no
  longer follows the rules of its property shows its error, and one [saved despite its
  format](#saving-despite-the-format) has to be accepted again.
- **The image** is copied by the server, from `copy_image_from` (see [saving an image](images.md#saving)), unless the
  form replaced or removed it.
- **The activity log** has an addition like any other: nothing says it is a copy.

[Entities](entities.md) are copied the same way.

## Filters

The page of an item type has one filter per [filterable](item-types.md#filterable) property, in the properties' order,
and so does the [page of an entity type](entities.md#the-page-of-a-type). The address holds them, by the slug of their
property, and an item must match them all:

| Kind | In the address | Matches |
| --- | --- | --- |
| `text`, `long_text` | `filters[title]=dune` | A text that contains it, ignoring case and accents; when the property has a [format](item-types.md#formats), its digits too, with or without the spaces and hyphens |
| `number` | `filters[year]=1965` | That number |
| `number` | `filters[year][from]=1960`, `filters[year][to]=1969`, or both | A number from one to the other, both included |
| `boolean` | `filters[read]=yes`, or `no` | That value; an item left on **Not set** matches neither |
| `entity` | `filters[author]=<entity id>` | A value that has the entity, with or without a [value of its own](#the-value-of-a-link) |

A `url` has no filter, nor has the value of a link. An unknown slug, a property that isn't filterable, a value that
makes no sense and an entity that is gone or of another type are ignored, never an error, so a bookmark outlives a
change of the type.

`PropertyFilters` (`src/models/filters.rs`) reads them, gives their conditions to `Item::of` and `Entity::of`, and adds
them to the links between pages. In `Item::of`, they come on top of the condition on the owner, so they never show
another user's items. A new kind of property decides what its filter asks for in `Wanted::read`, and whether it has one
by [default](item-types.md#filterable). No filter needs an index of its own: with 10,000 items of one user, a page and
its count take about 5 ms for a number or a yes/no, 20 ms for an entity, 30 ms for a text, and 330 ms at worst, for a
text that no long text contains.

### The filters on the page

`FilteredList` (`resources/js/components/filters/filtered-list.tsx`) is the frame that any filtered list can use: the
column and, below `lg`, the button, the chips and the panel, as the [design rules](design.md#filters) say. The page
gives it the fields and the active filters. `PropertyFilteredList` fills it with those of the properties:

- `usePropertyFilters` (`resources/js/hooks/use-property-filters.ts`) gives them what they hold, from `useFilterDrafts`,
  shared with the [activity log](activity-log.md#the-filters): it can be ahead of the list while typing, or say something
  that filters nothing, like 1965.5. `useFilterVisit` asks for the page.
- `resources/js/lib/property-filters.ts` turns the fields into the `filters` of the address and back.
- `RangeFilter` is the filter of a number, or of a date in the activity log, **Exactly** or **Between**. A number's
  starts as the [default filter](item-types.md#default-filter) of the property, unless the address says otherwise.

Without any item of the type, or any filterable property, the page shows none.

## Validation

`resolve_values` (`src/models/values.rs`), shared with [entities](entities.md), checks `values` against the properties
of the type, and drops the empty ones. Errors are keyed `values.<property id>`, or `values.<property id>.<row>` for an
entity of a property that takes several, by its position. The form shows each under its field or its row:

| Refused | Key |
| --- | --- |
| `values` that isn't an object, nor the JSON text of one | `errors.invalid`, on `values` |
| A key that isn't a property of the type | `errors.invalid` |
| A required property without a value | `errors.required` |
| A value invalid for its kind (see below) | The kind's key |
| A value that breaks a [rule of its property](#rules-of-a-property) | The rule's key |

`PropertyKind::check` (`src/models/property.rs`) checks a value that isn't empty, and gives the one to store:

| Kind | Form field | Accepted | Refused |
| --- | --- | --- | --- |
| `text` | An input, one line | A string of at most 255 characters | A longer one (`errors.too_long`) |
| `long_text` | A textarea; line breaks are kept | Any string, no length limit | — |
| `number` | `type="number"`, `step="1"` | A JSON whole number that fits a 64-bit integer | A decimal, or a whole number beyond 64 bits (`errors.whole_number`); a number sent as a string (`errors.invalid`) |
| `boolean` | **Not set** / **Yes** / **No**; only **Yes** / **No** when required | `true` or `false` | Anything else (`errors.invalid`) |
| `url` | Two inputs, the address and the text to show | An object with a [web address](#web-addresses) of at most 2,048 characters and an optional text of at most 255 | A text without an address (`errors.required`); an address that isn't safe (`errors.url`); either one too long (`errors.too_long`); another shape (`errors.invalid`) |
| `entity` | A [combobox](#the-field) and a **+** button | A list of ids of entities of the property's type, each once, and a single one without **Several values**. With [a value for each](#the-value-of-a-link), a list of objects, where an entity may repeat | Anything else (`errors.invalid`); a value associated with an entity, as its kind refuses it |

Any other type of value, like a number for a text, is `errors.invalid`. The rule of `entity` needs the property and the
entities that exist, so it isn't in `PropertyKind::check` but in `actions::values` (`checked_links`), for entities too.
A new property kind states its form field and its check in `PropertyKind::check` when it is introduced, as it states
whether it can be in a title (`PropertyKind::fits_header`) and associated with an entity
(`PropertyKind::fits_link_value`): add its row here and to the help's table of fields,
[`my-collection.md`](help/en/my-collection.md#fill-in-the-fields), in both languages.

The form checks some of these before sending, so that their errors show together (`draftErrors`, in
`resources/js/lib/item-values.ts`), in the rows of a property too: a required field left empty, a number that isn't
whole, text a number input can't read included, the rules of the property, and a web address that is missing its
address, isn't safe or is too long (`addressErrors`). A number's limit in the page is 2^53 − 1 (`Number.isSafeInteger`),
stricter than the server's 64 bits. The server checks everything again.

### Web addresses

A value of the `url` kind is an object, whose `text`, shown in place of the address, is left out when it's empty:

```json
{ "url": "https://www.example.com/dune", "text": "Publisher’s page" }
```

An address can come from anyone who edits an item or an entity, so it's checked twice, never by comparing prefixes:

- **The server parses it** with the `url` crate (`src/models/web_address.rs`). It refuses any scheme but `http` and
  `https`, an address without a host, and one with a user name or a password. An address that starts with a domain, like
  `example.com` or `example.com:8080`, gets `https://` first.
- **The page parses it again** before it makes a link (`openableUrl`, in `resources/js/lib/web-address.ts`). A stored
  value that isn't safe shows as plain text, so one that got in another way can't run a script. Every `href` made from a
  value comes from this function.

The server stores the address as the parser writes it, without the final slash that it adds to a domain alone: the
domain in lowercase, other characters encoded, and an accented domain in its `xn--` form, which also gives away a
look-alike letter. It never opens the address: no preview, no title lookup. The server and the page both run the cases
of `tests/fixtures/web-addresses.json`: add yours there when you change a rule.

`ShownValue` (`resources/js/components/shown-value.tsx`) shows the link on a card with `WebLink`: its text, or its
domain without `www.` (see the [rule for links](design.md#links-to-other-sites)). The activity log shows the text and
the address as plain text, like “Publisher’s page (https://www.example.com/dune)” (`addressText`).

### Rules of a property

`PropertyKind::check` also applies the [rules](item-types.md#rules) of the property, or those of the value it associates
with each entity. An empty value breaks none: only **Required** refuses it.

| Refused | Key |
| --- | --- |
| A number outside the limits | `errors.between`, `errors.at_least` or `errors.at_most`, by which limits there are |
| A text too short or too long, in characters | `errors.min_length_*`, `errors.max_length_*` |
| A text that isn't in the format | `errors.isbn`, `errors.barcode` |

The first two carry the limits in [their parameters](localization.md#messages-from-the-server). A text in the format is
stored [without its spaces and hyphens](item-types.md#formats).

### Saving despite the format

An old book can bear a wrong ISBN, so a value refused for its format, and for nothing else, can be saved as typed. The
form shows **Save despite this error** under the message (`ValueError`, in
`resources/js/components/items/value-error.tsx`), and sends the names of the checked values in `accept_format`: a
property id, or `<property id>.<row>` for a value associated with an entity.

- **The server reads `accept_format` only where it checks the format.** Limits, lengths and **Required** refuse a value
  whatever the list says.
- **An accepted value that is in the format** is stored like any other.
- **The checkbox starts checked** for a saved value that isn't in the format (`acceptedOf`), so that editing another
  field doesn't ask again. Changing the value unchecks it (`stillAccepted`).

## Links to entities

A property of the [`entity` kind](item-types.md#properties-that-link-to-entities) links an item to
[entities](entities.md), like a book to its authors. The item holds their ids, and pages show their titles or, in
headers, their [fields](item-types.md#fields-of-an-entity), so changing an entity changes it on every item.

Entities link to entities the same way, with the same code: what this section says of an item goes for them too.

### The value of a link

When its property [associates a value](item-types.md#a-value-for-each-entity) with each entity, like the role of each
actor in a film, a link is an object:

```json
{ "01J…": [{ "entity": "01J…", "value": "Neo" }, { "entity": "01J…" }] }
```

- `value` follows the kind of the value: a string, an integer, a boolean, or an entity's id. It's left out when it's
  empty, and required (`errors.required`) when the property says so.
- The same entity can be there several times, and even identical rows are kept, in their order: an actor can have two
  roles. Without a value, an entity is there once.
- **A plain id is a link without a value.** Adding a value to a property rewrites no item: those saved before keep their
  plain ids until their next save, and saving one unchanged isn't a change for the activity log
  (`as_stored_now`, in `src/models/values.rs`).

`Link` (`src/models/link.rs`) reads both shapes, and `readLink` (`resources/js/lib/item-values.ts`) does on the page:
read links through them only. Whether a value is an entity depends on the property, never on what the text looks like
(`TypeProperty::entities_in`).

### No broken links

JSON has no foreign key, so locks on the entity's row keep a link, or its value when it's an entity, from pointing to
nothing:

- **Saving an item or an entity** reads the entities it links to with `FOR KEY SHARE` (`Entity::hold`), in the
  transaction that writes it. An entity already deleted is `errors.invalid`; the others can't be deleted until the save
  ends. Saving an entity also [locks those its title shows](entities.md#titles-made-of-other-entities).
- **Deleting an entity** locks its row for update, then counts the items and the entities that link to it or have it as
  the value of a link (`Item::counts_by_entity`, `Entity::counts_by_entity`), and is
  [refused](entities.md#deleting-an-entity) when there are any.

So whichever comes second sees what the first did. Both also apply to other users' items: the counts cover everyone's
items, and never say whose they are.

### The items of an entity

`/?entity=<id>` limits **All** to the user's items that use an entity: those that link to it, or have it as the value of
a link. An item doesn't use what its entities link to: a book uses its author, not the author's country. The [list of
entities](entities.md#the-page-of-a-type) links there, with how many there are.

- **An unknown or malformed id** redirects to `/`. The links between pages, and the redirect from a page past the last
  one, keep the entity.
- **The page** names the entity in a chip under the title (`EntityFilter`, in
  `resources/js/components/items/entity-filter.tsx`), like “Author: Frank Herbert”, whose × leads to `/`. When none of
  the user's items uses it anymore, `NoItemOfEntity` says so and offers the whole collection. As **All** mixes types, it
  has no [filter](#filters) to combine with it.
- **Adding or copying an item** from there leads to `/`, since the new item may not use the entity.

`Records::naming` (`src/models/records.rs`) is the one condition that says whether an item, or an entity, uses an
entity, in each shape a link has in `values`. `Item::of` filters with it, and `Item::counts_by_entity` and
`Entity::counts_by_entity` count with it, so the number and the list agree, and an item that uses the entity twice
counts once. A [filter](#filters) has a condition of its own, on a single property. `Records::naming` compares `values`
with an array of the possible shapes: written as a join, PostgreSQL doesn't always use the GIN index, and can read every
row.

### The field

`EntityCombobox` (`resources/js/components/items/entity-combobox.tsx`) is a [combobox](design.md#fields) of the entities
of a type, each with its title and its subtitle. It holds one entity, with a button to clear it. A [filter](#filters) is
the same field without the **+** button. With **Several values**, the field is `EntityRows` (`entity-rows.tsx`): a
search that adds an entity, then a row for each, in the order they were added.

- **A row** has its entity, which can change without losing its place or its value, the field of its value if the
  property associates one (`PropertyControl`, which also makes the field of a property), and a × that removes it.
- **Adding a row** moves the focus to its value. Without one, the focus stays in the search.
- **Without a value**, the search and the other rows leave out the entities already there (`?except[]=`).
- **The list** comes from `GET /entities/{slug}/options` each time it opens: the first 20 entities (see
  [entities](entities.md#routes)).
- **The search** is always active, however few entities the type has: typing searches all of them on the server, with
  the same route. The list says when nothing matches the text (`entities.no_match`) and, without a text, when the
  type is empty (`entities.none`).
- **The + button**, which a row's entity doesn't have, opens the form of a new entity over the one it's in, the same
  `ValuesDialog` as the entities' page, [duplicates](entities.md#duplicates) included. The text left in the search fills
  in the first text property of the entity type's title (`titleTextProperty`). The form is sent with `useJsonForm`,
  without an Inertia visit, so the form under it keeps what was typed. The new entity is then chosen, and the search
  finds it at once. That form has the button too, but not the third one: each form knows its level (`useFormLevel`), and
  `deepestAdding` is the last that adds.

`useEntityLinks` (`resources/js/hooks/use-entity-links.ts`) holds what the page knows of the entities: the titles and
values the server sent, and those of the entities chosen or added since. `EntityLinksContext` gives it to the fields.

## The page

`/` shows every item, or with `?entity=` only [those of an entity](#the-items-of-an-entity), and `/collection/{slug}`
those of one type. `resources/js/pages/Collection.tsx` renders both: with `itemTypeId`, the title is the type's plural
name, the cards have no type badge, and the button, like **Add a book**, opens the form of that type without asking for
it.

The links to these pages, **All** then one per item type, each with how many items the user has, are tabs under the
header from `lg` up, and a group of the phone's menu below (see the [header's rules](design.md#the-header)). Both take
them from `collectionLinks` (`resources/js/lib/navigation.ts`), which reads `collectionMenu`, a [shared
prop](authentication.md#shared-props), since the menu shows on every page. **All** has the sum of the types' counts
(`Item::counts_by_type`, one query, for the signed-in user only). Without any item type, there are no tabs, and the menu
has the single link **My collection**.

The page holds the empty states, the button that adds, the dialog to choose a type when there are several, the list and
its dialogs; the item form is `ValuesDialog` (`resources/js/components/values-dialog.tsx`), shared with
[entities](entities.md), with an `ImageField`, and the card lives in `resources/js/components/items/`. The layout
follows the [interface design rules](design.md): the list is newest first, so adding is a button in the page header
rather than a dashed box after the last item, and the links between pages go under the last card (see
[lists](design.md#lists)). The empty states depend on `items.total`, the items of every page. That of a type names it,
like “No books yet” (`emptyTitle`, in `item-title.tsx`). When it's the [filters](#filters) that leave nothing, the page
says “No matching books” instead, and offers to clear them.

Each card shows the item's image at its left (`ItemImage`), or a grey square as wide when it has none, and everything
else at its right, on a phone too. It renders its title and subtitle with `renderHeader` (see
[rendering](item-types.md#rendering)), or “Untitled {singular}” when no template is usable, and, on `/` only, a badge
with the type's singular name. Under them, it shows the properties its type's [card layout](item-types.md#card-layout)
places, those with a value, each with its label: the left and right columns side by side, then the wide area across the
card, its labels above their values. A property in **Available properties** never shows there, and a placed one always
does when it has a value, even when the header shows it too. A type without a layout shows nothing under the header. A
yes/no shows “Yes” or “No”; **Not set** is empty, so hidden. An empty area takes no space: with only one column to show,
it takes the card's width.

The card reads its width through container queries (`@container`, `@sm:`), not the screen's: the image narrows from 128
to 88 px on a narrow card, and the areas, measured without the image, stack on a phone: left, then right, then wide.
`ItemCardContent`, in `item-card.tsx`, renders it, for **My collection** and for the Layout step's preview alike;
`cardAreas`, in `resources/js/lib/item-layout.ts`, picks what each area shows, with its Vitest tests in
`item-layout.test.ts`.

Titles, cards and messages show the texts in the [format](item-types.md#formats) of their property, and the entities
with commas between several. An entity without a title is “Untitled author”. `useEntityLinks` prepares the values in two
forms:

- `named`, for titles, subtitles and messages: each entity once, with its name and the values of its
  [fields](item-types.md#fields-of-an-entity), which `renderHeader` chooses from.
- `detailed`, for the properties of the card, with the entities as [segments](item-types.md#rendering): each once, at
  the place of its first row, by the fields that the [card layout](item-types.md#card-layout) chooses or by its name,
  followed by its values in parentheses, like “Keanu Reeves · Canadian (Neo, Thomas Anderson), Laurence Fishburne
  (Morpheus)”. An entity without a value has nothing after it. A yes/no shows its label when it's yes, and nothing
  otherwise. A stand-in (`uncopiedHyphen`) replaces the hyphens of an ISBN, which `UncopiedHyphens` shows as generated
  content: copying the ISBN gives its digits only, and a screen reader still reads the hyphens.

The server sends no toast for items: their message names the item by its rendered title, which only the page knows,
so the page shows it itself (`items.added_*`, `items.saved_*`, `items.deleted_*`, by the type's gender).

## Activity log

Items have their own log, `items` (`LogName::Items`). `Item` implements `ActivityModel` with `log_only(["values"])`,
and each entry keeps, in its properties, what it needs to read once the type or its properties change or go:

| Property | What |
| --- | --- |
| `title` | The title that the type's header gives the item, after the change; `null` when it's untitled. Missing from the entries recorded before it was kept |
| `item_type_id` | The item's type |
| `singular`, `gender` | The type's singular name, for the tag after the title and for “Untitled book”, and its gender |
| `labels` | Every property's label, by property id, to name the changed values |
| `image` | What happened to the image: `added`, `replaced` or `removed`. Left out when it didn't change, and for a deletion |
| `link_values` | The `label` and the `kind` of the value that each property [associates with its entities](#the-value-of-a-link), by property id. Left out when none does |
| `entities` | The `title` of each entity the item links to or has as the value of a link, before or after the change, with the `singular` name of its type, by entity id |

`Item::before_activity_logged` reads all but `title`, `image` and `entities` from the item's type, so each write loads
it first, with its properties. The titles of the entities take a query, which that function can't make: `actions::items`
writes the item `without_logging`, and records the entry itself, with the titles and the image's change
(`actions::values::record`, which entities use too). The item's own title comes from `ItemType::title_of`, with the
entities as [the header shows them](item-types.md#header), by their chosen fields or by their title; an entity with
neither is left out of it. An edit of the image alone has an entry too, with no changed value (`log_empty_changes`); an
edit that changes nothing has none.

The [activity log](activity-log.md#how-an-entry-is-shown) page shows them as “Demo User added **Dune** `Book`”, with the
values it starts with, or “edited”, with what changed in each value. An entity has the values associated with it, like
“Keanu Reeves (Neo)”, and the image is a line like the others: **Added**, **Replaced** or **Removed**.

## History

The history button of a card, before the delete button, opens every change of the item, from these entries, for its
owner only: see [the history of an item or an entity](activity-log.md#the-history-of-an-item-or-an-entity). They are
[kept as long as the item](activity-log.md#retention). An item without entries, like those of the demo data, says “No
changes recorded yet.”

## What item types do with items

- **Deleting an item type deletes its items,** every user's, in the same transaction, through the foreign key's
  cascade. Its confirmation says how many: “Its properties and its 12 books will be deleted too.” The type's
  `deleted` entry in the activity log records that number (see [deleting a type](item-types.md#deleting-a-type)). The
  files of their images go once it's committed (see [images](images.md#deleting)).
- **A property that items use can't be deleted, nor change kind or entity type,** while any item, of any user, has a
  value for it, nor lose **Several values** while an item has several. Renaming it stays allowed, since `values` holds
  its id.
- **A property that no longer associates the same value with its entities deletes those values,** in every user's items,
  after a confirmation. The entities stay (see [deleting the values](item-types.md#deleting-the-values)).

For these messages, `GET /item-types` sends each type's `items_count`, and `propertyItemCounts`, the number of items
holding a value for each property (`Item::counts_by_property`), `severalValuesItemCounts`, the number of those with
several entities, and `linkValueItemCounts`, the number of those with a value for an entity. [Item
types](item-types.md#when-items-use-a-property) gives the details.
