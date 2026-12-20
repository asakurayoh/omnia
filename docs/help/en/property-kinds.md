---
section: administration
order: 2
permission: manage item types
---

# Property types

Each property of an item type has a type, chosen in **Type** when adding or editing it.

| Type | What it holds | Example | Title and subtitle |
| --- | --- | --- | --- |
| **Text** | A short line | An author, a publisher, a reference | Yes |
| **Long text** | Paragraphs | A description, notes | No, too long |
| **Number** | A whole number | A number of pages, a year | Yes |
| **Yes/No** | A choice between yes and no | Read, signed, complete | No |

**Title and subtitle** says whether the property can be part of an item’s title or subtitle, in the item type’s
[header](item-types.md#set-up-the-header).

## Other fields of a property

| Field | What it does |
| --- | --- |
| **Label** | The name of the property, as users see it |
| **Slug** | Identifies the property: lowercase letters and digits, in words joined by single hyphens, like `first-edition`. Unique within its type; two types may both have an `author` property. It follows the label until you change it |
| **Required** | Whether the property must have a value. A required **Yes/No** must be **Yes** or **No** |

## In the item form

When users add or edit an item, each property is a field labelled with its **Label**, and its type sets the field and
what it accepts: a whole number for a **Number**, up to 255 characters for a **Text**. See
[Manage your collection](my-collection.md#fill-in-the-fields) for every type's field.

See [Manage item types](item-types.md) to add or change properties.
