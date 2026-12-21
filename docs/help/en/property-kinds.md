---
section: administration
order: 3
permission: manage item types, manage entity types
---

# Property types

Each property of an item type or an entity type has a type, chosen in **Type** when adding or editing it.

| Type | What it holds | Example | Title and subtitle |
| --- | --- | --- | --- |
| **Text** | A short line | An author, a publisher, a reference | Yes |
| **Long text** | Paragraphs | A description, notes | No, too long |
| **Number** | A whole number | A number of pages, a year | Yes |
| **Yes/No** | A choice between yes and no | Read, signed, complete | No |

**Title and subtitle** says whether the property can be part of the title or subtitle of an item or an entity, in the
**Header** of its type.

## Other fields of a property

| Field | What it does |
| --- | --- |
| **Label** | The name of the property, as users see it |
| **Slug** | Identifies the property: lowercase letters and digits, in words joined by single hyphens, like `first-edition`. Unique within its type; two types may both have an `author` property. It follows the label until you change it |
| **Required** | Whether the property must have a value. A required **Yes/No** must be **Yes** or **No** |

## In the form

When users add or edit an item or an entity, each property is a field labelled with its **Label**, and its type sets the
field and what it accepts: a whole number for a **Number**, up to 255 characters for a **Text**. See [Manage your
collection](my-collection.md#fill-in-the-fields) for every type's field.

To add or change properties, see the help page **Manage item types** or **Manage entity types**, depending on what you
manage.
