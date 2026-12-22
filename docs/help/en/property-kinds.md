---
section: administration
order: 3
permission: manage item types, manage entity types
---

# Property types

Each property of an item type or an entity type has a type, chosen in **Type** when adding or editing it.

| Type | What it holds | Example | Title and subtitle |
| --- | --- | --- | --- |
| **Text** | A short line | A title, a reference, a serial number | Yes |
| **Long text** | Paragraphs | A description, notes | No, too long |
| **Number** | A whole number | A number of pages, a year | Yes |
| **Yes/No** | A choice between yes and no | Read, signed, complete | No |
| **Entity** | A link to one or several shared entities. For item types only | The authors of a book, its publisher | Yes |

**Title and subtitle** says whether the property can be part of the title or subtitle of an item or an entity, in the
**Header** of its type.

An **Entity** in a title or a subtitle shows the entity’s own title. Several are separated by commas, like “Terry
Pratchett, Neil Gaiman”. To choose between a **Text** and an **Entity**, see [Item types, properties and
items](concepts.md#link-items-to-entities).

## Other fields of a property

| Field | What it does |
| --- | --- |
| **Label** | The name of the property, as users see it |
| **Slug** | Identifies the property: lowercase letters and digits, in words joined by single hyphens, like `first-edition`. Unique within its type; two types may both have an `author` property. It follows the label until you change it |
| **Entity type** | For an **Entity** only: which entities it links to, like **Authors**. Until an administrator creates an entity type, **Entity** can’t be chosen |
| **Several values** | For an **Entity** only: whether an item can link to several, like a book with two authors. Otherwise, it links to one |
| **Associate a value with each entity** | For an **Entity** with **Several values** only: whether each item says something about each of its entities (see [A value for each entity](#a-value-for-each-entity)) |
| **Required** | Whether the property must have a value. A required **Yes/No** must be **Yes** or **No** |

## A value for each entity

A film doesn’t only have actors: each one plays a role in it. With **Associate a value with each entity**, users fill in
that role beside each actor. It has its own fields:

| Field | What it does |
| --- | --- |
| **Value label** | What the value is called, like “Role” |
| **Value kind** | **Text**, **Number**, **Entity** or **Yes/No**. An **Entity** also asks for its **Entity type**, like “Characters” |
| **Value required for each entity** | Whether each entity must have a value |

The value shows on the item’s card, in parentheses after the entity: “Keanu Reeves (Neo, Thomas Anderson)”. A **Yes/No**
shows its label when it’s **Yes**, and nothing otherwise. Titles and subtitles show only the entities.

A property has one such value at most. To change or remove it once items use it, see the help page **Manage item
types**.

## In the form

When users add or edit an item or an entity, each property is a field labelled with its **Label**, and its type sets the
field and what it accepts: a whole number for a **Number**, up to 255 characters for a **Text**. See [Manage your
collection](my-collection.md#fill-in-the-fields) for every type's field.

To add or change properties, see the help page **Manage item types** or **Manage entity types**, depending on what you
manage.
