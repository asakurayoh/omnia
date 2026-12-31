# Item types

Each space collects something different: books, records, figurines. Its managers describe each of these as an item type.

This page explains what an item type holds, how managers create, change, order and delete the types and their fields,
how they share a field between types, and how the code stores all this. Spaces don't hold items yet: the form to fill
one in will come from the fields, in their order.

## What a type holds

| | Rule |
| --- | --- |
| Plural name, singular name | Both required, 100 characters at most, on one line |
| Address | 2 to 40 characters: lowercase letters without accents, digits and hyphens. A hyphen can't come first or last. Two types of a space can't have the same, but two spaces can |
| Grammatical gender | Masculine or feminine, asked only in a space in French |
| Icon | One of the list, which has a search |

The address is for the pages of the items, which don't exist yet. It will always follow a fixed word in their path, so no
word is reserved: a type can be called "Journal". The pages that manage the types use their ID instead.

## Manage the types

A manager, or a superadmin who [visits](spaces.md#visit-a-space) the space, opens **Item types** in the menu. The other
members get a 403, and anyone else the [usual answer](spaces.md#who-can-open-a-space).

- **Create:** the address follows the plural name until someone changes it. If another type has it, the form says so, and
  the manager chooses another: Omnia never adds a number to it. The new type goes at the end of the list. It starts with
  one [field](#manage-the-fields-of-a-type), "Name" or "Nom" in the language of the space: a required text.
- **Change:** the same choices. The form warns that an old address doesn't redirect.
- **Order:** drag the handle of a type, or press its arrows. The order is saved at once. If that fails, a message says so.
- **Delete:** after a confirmation, the type is deleted with the fields that belong to it. The
  [shared ones](#share-a-field-between-types) stay.
- **When someone else just deleted the type:** changing, deleting or opening it leads back to the list, with a message.

The [journal](spaces.md#read-the-journal) records when a type is created, changed or deleted, but not a change of order.

After a [change of language](spaces.md#change-the-settings), the types stay as they are. In a space that becomes French, a
type without a gender counts as masculine, and its form asks for the gender at the next change. A space that becomes
English keeps the genders without showing them.

## Manage the fields of a type

In the list of the types, the name of a type opens its fields. The same people can open these pages.

| | Rule |
| --- | --- |
| Name | Required, 100 characters at most, on one line. Two fields of a type can have the same |
| Address | 1 to 40 characters, with the same rules as for a type. Two fields of a type can't have the same, but two types can each have a `name` |
| Kind | One of those below. It never changes once the field is created |
| Help text | Optional, 500 characters at most, on several lines if needed |
| Required | Whether an item can be saved without a value. A yes/no is never required |

| Kind | Settings | What a value will be |
| --- | --- | --- |
| Text | Maximum length, up to 255; format: none, ISBN, barcode or email | One line |
| Long text | Maximum length, up to 10,000 | Several lines of plain text |
| Number | Decimals, from 0 to 4; minimum; maximum | An exact number of 15 digits at most, both limits included |
| Year | None | A whole number from 1 to 9999 |
| Date | None | A day, a month and a year |
| Duration | None | Typed like `1h33m40s` |
| Link | Several values | An `http` or `https` address, with an optional text to show |
| Yes/no | None | "No" to start with |

An empty maximum length means the most that the kind allows, and the one of an ISBN is at least 10. The minimum can't be
above the maximum, and neither can have more decimals than the field. A space in French writes them with a comma, but a
point works too. A space in English refuses the comma, which could separate thousands.

- **Add:** choose **New field**, or **Shared field** for [one that exists](#share-a-field-between-types). The address of
  a new one follows the name until someone changes it. The form shows only the settings of the kind. The new field goes
  at the end.
- **Change:** everything but the kind. The form warns that an old address doesn't redirect, and that existing items
  don't change: each one is checked the next time it is saved.
- **Order:** as for the types.
- **Delete:** after a confirmation. A shared field has [**Remove**](#share-a-field-between-types) instead. The last
  field of a type can't be deleted, even the one that came with it.
- **When someone else just deleted the field, or removed it from the type:** changing, deleting or opening it leads back
  to the list of the fields, with a message.

The [journal](spaces.md#read-the-journal) records when a field is added, changed or deleted, with the name of its type, but
not a change of order.

## Share a field between types

A field belongs to a single type, unless it is shared: a manager shares a field of a type, or creates a shared one. A
shared field, like "Location", is defined once and used by the types that managers choose. It never goes back to a
single type.

| The same in every type | Specific to each type |
| --- | --- |
| Name, address, kind, help text and settings | Its place in the order, and whether it is required |

In the list of the fields of a type, a badge marks the shared ones, with the number of types that use each. From there,
a manager can:

- **Share** a field of the type: open it with **Change**, then press **Share**, below the form, and confirm. It keeps
  its place.
- **Add** a shared field: **Add a field**, then **Shared field**, lists those that the type doesn't have. The field goes
  at the end.
- **Change** a shared field: the form names the types where the change shows. Only "Required" stays in this type.
- **Remove** a shared field from the type, after a confirmation. It stays in the others, and can be added again, even
  when no type uses it any more.

**Shared fields**, under **Item types** in the menu, lists them by name, with the types that use each. Managers create,
change and delete them there. The confirmation of a deletion names the types that lose the field. If someone else just
deleted one, opening, changing or deleting it leads back to this list, with a message.

Omnia refuses:

- an address that another field already has in one of the types concerned, when a manager changes the address of a
  shared field or adds the field to a type. The message names the type and the field in the way. Two shared fields can
  have the same address, as long as no type uses both.
- to remove or delete the only field of a type. The message names the types.
- to change or delete a shared field when someone just added it to a type that the page didn't name. The page then names
  that type, and the manager can confirm again.

The [journal](spaces.md#read-the-journal) records when a field is shared, and when a shared one is created, added to a
type, changed, removed from a type or deleted. A change of "Required" is recorded as a change of the field in its type.

## How the types are stored

| Table | One row for |
| --- | --- |
| `item_types` | A type, with its `position` in the list |
| `fields` | A field, with the type that it belongs to, or none when it is shared, its kind and its settings: one column for each, empty when the kind doesn't have it |
| `field_places` | The place of a field in a type: its `position` and whether it is required |

The order and "required" belong to the place, not to the field: a shared field has a place in each type that uses it.
Deleting a type deletes its places and the fields that belong to it, through the foreign keys. A shared field has no
type, so it stays.

Write these tables only through [`src/actions/item_types.rs`](../src/actions/item_types.rs) and its `fields` and
`shared_fields` modules. They make each change wait for the previous one in the space: two types, or two fields of a
type, never get the same place, two orders saved at the same time never mix, and two deletions at the same time never
leave a type without a field. The page sends the whole order. A row that it didn't know goes last, and one that is gone
is ignored.

The database refuses the same address twice among the fields that belong to a type, but it can't see the shared ones. So
`fields::taken` checks every address, inside the same lock. The values of an item will refer to the ID of the field,
never to its name or address.

## Add a kind of field

1. Add it to `FieldKind` in `src/models/field.rs`, and choose there which `Settings` it has.
2. In `src/support/field_kinds.rs`, add it to `all()`, which the form offers, and its title and explanation to
   `describe()`. Add their French to `lang/fr.json`.
3. Add it to the `FieldKind` type of `resources/js/components/field-form.tsx`, and its settings to the form there.
4. Add a field of this kind to the demo data: a test fails without one of each kind of `all()`.

A new setting also needs:

- a column, in a migration and in `Settings`
- its value in `settings()`, in `src/actions/item_types/fields.rs`, and its label in `src/support/journal.rs`, for the
  journal and the list of the fields
- in `src/http/handlers/fields.rs`, its place in `FieldForm`, its rule, and its value in `for_form`: without the last
  one, the form would empty it at the next change
- in `resources/js/components/field-form.tsx`, its control in `KindSettings`, and its name in `SETTINGS`: otherwise its
  error stays when someone chooses another kind

## Add an icon

The icons come from [Lucide](https://lucide.dev/icons). To add one:

1. Add its Lucide name and its English title to `src/support/icons.rs`, and the French title to `lang/fr.json`. The search
   looks in the titles of the language of the space, and in the Lucide names.
2. Add its drawing to `resources/js/lib/icons.ts`. A test fails when it is missing.

Don't remove an icon that a type may have: its form would refuse to save until someone chooses another.
