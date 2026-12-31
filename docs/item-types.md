# Item types

Each space collects something different: books, records, figurines. Its managers describe each of these as an item type.

This page explains what an item type holds, how managers create, change, order and delete them, and how the code stores
them. Spaces don't hold items yet: a type only has its first field.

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
  one field, "Name" or "Nom" in the language of the space: a required text.
- **Change:** the same choices. The form warns that an old address doesn't redirect.
- **Order:** drag the handle of a type, or press its arrows. The order is saved at once. If that fails, a message says so.
- **Delete:** after a confirmation, the type is deleted with the fields that belong to it.
- **When someone else just deleted the type:** changing, deleting or opening it leads back to the list, with a message.

The [journal](spaces.md#read-the-journal) records when a type is created, changed or deleted, but not a change of order.

After a [change of language](spaces.md#change-the-settings), the types stay as they are. In a space that becomes French, a
type without a gender counts as masculine, and its form asks for the gender at the next change. A space that becomes
English keeps the genders without showing them.

## How the types are stored

| Table | One row for |
| --- | --- |
| `item_types` | A type, with its `position` in the list |
| `fields` | A field, with the type that it belongs to |
| `field_places` | The place of a field in a type: its `position` and whether it is required |

The order and "required" belong to the place, not to the field. Deleting a type deletes its fields and its places, through
the foreign keys.

Write these tables only through [`src/actions/item_types.rs`](../src/actions/item_types.rs). It makes each change wait for
the previous one in the space: two types never get the same place, and two orders saved at the same time never mix. The
page sends the whole order. A type that it didn't know goes last, and one that is gone is ignored.

## Add an icon

The icons come from [Lucide](https://lucide.dev/icons). To add one:

1. Add its Lucide name and its English title to `src/support/icons.rs`, and the French title to `lang/fr.json`. The search
   looks in the titles of the language of the space, and in the Lucide names.
2. Add its drawing to `resources/js/lib/icons.ts`. A test fails when it is missing.

Don't remove an icon that a type may have: its form would refuse to save until someone chooses another.
