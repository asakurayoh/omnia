---
section: administration
order: 2
permission: manage item types
---

# Property types

Each property of an item type has a type, chosen in **Type** when adding or editing it.

| Type | What it holds | Example |
| --- | --- | --- |
| **Text** | A short line | An author, a publisher, a reference |
| **Long text** | Paragraphs | A description, notes |
| **Number** | A quantity or an amount | A number of pages, a price |
| **Yes/No** | A choice between yes and no | Read, signed, complete |

## Other fields of a property

| Field | What it does |
| --- | --- |
| **Label** | The name of the property, as users see it |
| **Slug** | Identifies the property: lowercase letters and digits, in words joined by single hyphens, like `first-edition`. Unique within its type; two types may both have an `author` property. It follows the label until you change it |
| **Required** | Whether the property must have a value |

See [Manage item types](item-types.md) to add or change properties.
