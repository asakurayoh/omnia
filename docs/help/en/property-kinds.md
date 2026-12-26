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
| **Date** | A year, a month or a day | When a book was first published, when you bought it | Yes |
| **Link** | A web address, with an optional text to show in its place | A publisher’s website, a page about the item | No |
| **Gallery** | Several images, in an order | Photos, a back cover, signs of wear | No |
| **Entity** | A link to one or several shared entities | The authors of a book, the country of a publisher | Yes, unless it links to entities of the same type |
| **Item** | A link to one or several other items of the same user; for item types only | The book that another one follows, another edition | No |

**Title and subtitle** says whether the property can be part of the title or subtitle of an item or an entity, in the
**Header** of its type.

An **Entity** in a title or a subtitle shows the entity’s own title, or the fields chosen in the **Header** of the
type, like an author’s name and nationality. Several are separated by commas, like “Terry Pratchett, Neil Gaiman”.
Elsewhere on the card, the fields are chosen in the **Layout**. To choose between a **Text** and an **Entity**, see
[Item types, properties and items](concepts.md#link-items-to-entities).

A **Link** opens in a new tab from the card (see [Add a web address](my-collection.md#add-a-web-address)). A property
that has values can’t change between **Text** and **Link**: to turn the addresses of a **Text** into links, add a
**Link** property and fill it in.

A **Gallery** adds to the image that an item or an entity can already have, and doesn’t replace it. A type can have
several, each with its own name, like **Photos** and **Damage**. On an item’s card, it only goes in the area across the
card (see [Add several images](my-collection.md#add-several-images)).

An **Item** links items to each other (see [Links between items](#links-between-items)). It shows their titles on the
card, each a link to the item’s page.

## Other fields of a property

| Field | What it does |
| --- | --- |
| **Label** | The name of the property, as users see it |
| **Slug** | Identifies the property: lowercase letters and digits, in words joined by single hyphens, like `first-edition`. Unique within its type; two types may both have an `author` property. It follows the label until you change it |
| **Entity type** | For an **Entity** only: which entities it links to, like **Authors**. A property of an entity type can link to entities of the same type. Until an administrator creates an entity type, **Entity** can’t be chosen |
| **Item types** | For an **Item** only: which items it links to, those of one type, of several, or of **All item types**, even those added later. It can be the type of the property itself |
| **Validation/Format** | For a **Text** only: what users can write (see [Formats](#formats)) |
| **Minimum length**, **Maximum length** | For a **Long text**, or a **Text** with **Any text**: how many characters it needs, and how many it can have. A **Text** never has more than 255 |
| **Minimum**, **Maximum** | For a **Number** only: the smallest and the largest number accepted, like 1450 and 2100 for a year |
| **Precision** | For a **Date** only: what users choose (see [Precision of a date](#precision-of-a-date)) |
| **Maximum number of images** | For a **Gallery** only: how many images it takes, from 1 to 50; 10 at first. Lowering it deletes nothing: a gallery that has more keeps its images, and takes no other until it has fewer |
| **Filterable** | Whether [the lists](my-collection.md#filter-a-list) have a filter for the property. Checked at first, except for a **Long text**, a **Link** and a **Gallery**. Choosing another **Type** sets it as usual for that type, unless you have changed it since opening the dialog. The filter of a **Link** or a **Gallery** only finds the empty ones or the filled ones. An **Item** has no filter, so it doesn’t have this field. With a filter, the names of an **Entity** are [links on the cards](my-collection.md#follow-an-author-or-another-entity) of the page of an item type. Without a filter, the property stays in the forms and on the cards, and its values are kept |
| **Default filter** | For a **Number** or a **Date** that is **Filterable** only: how its filter starts, in [the lists](my-collection.md#filter-a-list). **Exactly** looks for one value, like a number of players; **Between** looks from one to another, like years. Users can switch to the other one |
| **Sortable** | Whether [the lists](my-collection.md#sort-a-list) can be sorted by the property. Unchecked at first. A **Long text**, a **Link**, a **Gallery**, an **Item** and an **Entity** with **Several values** can’t be sorted by, so they don’t have this field. An **Entity** sorts as in its own list sorted by **Title**. The **Sort title** of a type doesn’t need this box |
| **Several values** | For an **Entity** or an **Item** only: whether an item, or an entity, can link to several, like a book with two authors. Otherwise, it links to one. A **Two-way** property always takes several |
| **Associate a value with each entity** | For an **Entity** with **Several values** only: whether something is said about each of the entities (see [A value for each entity](#a-value-for-each-entity)) |
| **Required** | Whether the property must have a value: its field then has a `*` in the forms. A required **Yes/No** must be **Yes** or **No**, and a required **Gallery** needs at least one image. A **Two-way** property is never required. To require one only in some cases, use the **Validation rules** at the end of the **Properties** of the type: any type of property can be in one, except an **Item** |
| **Share with other item types** | For the property of an item type only: whether other item types can use it too. The names of a shared **Entity** are [links on the cards](my-collection.md#follow-an-author-or-another-entity) of **All** |
| **Two-way**, **Label the other way** | For a shared **Item** only: whether each link shows on both items, and what the other one says (see [Links between items](#links-between-items)) |

The formats, lengths and limits are optional, and so is the precision of a date, which has [its own
rules](#precision-of-a-date). You can change a format, a length or a limit at any time, even once items or entities have
values: the values already there stay as they are. One that no longer fits a length or a limit must be corrected the
next time someone saves its item or entity. One that isn’t in a new format can stay: its form shows the error, with
**Save despite this error** already checked.

## Formats

| Format | What it accepts | How it shows |
| --- | --- | --- |
| **Any text** | Anything | As written |
| **ISBN** | The number of a book: 13 digits that start with 978 or 979, or 10 digits, the last of which can be an X | `978-2-07-036822-8` or `2-07-036822-X` |
| **Barcode** | The number under a barcode: a UPC of 12 digits, or an EAN of 8 or 13 | `9782070368228` |

Users can write an **ISBN** or a **Barcode** with or without spaces and hyphens: cards, titles and lists show it the
same way. Omnia checks its last digit, which reveals most typing mistakes. When the number printed on an item is really
wrong, users can save it anyway (see [Correct a value that is
refused](my-collection.md#correct-a-value-that-is-refused)).

The hyphens of an ISBN are at their official places, which depend on its country and its publisher. Omnia gets them from
the International ISBN Agency, and updates them every week. An ISBN that the agency hasn’t assigned to a publisher shows
without hyphens.

## Precision of a date

A date can be known only in part, like a book published in 1965. **Precision** says how much of it users give:

| Precision | What users choose | How it shows |
| --- | --- | --- |
| **Chosen in the form** | A year, a month or a day, for each date | Only as precisely as it was entered |
| **Year** | A year | 1965 |
| **Month** | A month and its year | August 1965 |
| **Day** | A whole date | August 1, 1965 |

You can go back to **Chosen in the form** at any time. The three others can’t be chosen while items or entities have
dates with another precision: a small dialog says how many, like “5 books have a more precise date: 3 to the month and 2
to the day”. Correct these dates first, or keep **Chosen in the form**.

## A value for each entity

A film doesn’t only have actors: each one plays a role in it. With **Associate a value with each entity**, users fill in
that role beside each actor. It has its own fields:

| Field | What it does |
| --- | --- |
| **Value label** | What the value is called, like “Role” |
| **Value kind** | **Text**, **Number**, **Date**, **Entity** or **Yes/No**. An **Entity** also asks for its **Entity type**, like “Characters” |
| **Validation/Format**, lengths, limits and **Precision** | The same as for a property, by **Value kind** |
| **Value required for each entity** | Whether each entity must have a value: its label then has a `*` in the forms |

The value shows on the item’s card, in parentheses after the entity: “Keanu Reeves (Neo, Thomas Anderson)”. A **Yes/No**
shows its label when it’s **Yes**, and nothing otherwise. Titles and subtitles show only the entities. For a
property of an entity type, the value shows in the entity’s form and, if it has one, on its page.

A property has one such value at most. To change or remove it once it’s filled in, see the help page **Manage item
types** or **Manage entity types**, depending on what you manage.

## Links between items

An **Item** property links an item to others of the same collection, like a book to its sequel. Users only find their
own items in it, and see only their own links.

At first, a link goes one way: with **Sequel to**, “Dune Messiah” says “Sequel to: Dune”, and “Dune” says nothing. To
show it on both, check **Share with other item types**, then **Two-way**. Adding or removing the link on one item then
does the same on the other.

**Label the other way** is what the other item says:

| Label | Label the other way | Dune Messiah says | Dune says |
| --- | --- | --- | --- |
| Sequel to | Prequel to | Sequel to: Dune | Prequel to: Dune Messiah |
| Other editions | Empty | Other editions: Dune | Other editions: Dune Messiah |

With a second label, users have two fields, one for each way, since a book can be the sequel to one and the prequel to
another. They stay together in the form and on the card.

- **To choose both items’ types,** name them all in **Item types**: each field only finds the items of these types.
- **Both types should use the property.** A link to an item whose type doesn’t is kept, and shows on it once its type
  uses the property.
- **Once items are linked,** some of this can no longer change (see the help page **Manage item types**).

When a property names several types, or all of them, each linked item says its own after its title: “Dune · Film”.

## In the form

When users add or edit an item or an entity, each property is a field labelled with its **Label**, and its type sets the
field and what it accepts: a whole number for a **Number**, a year, a month or a day for a **Date**, up to 255
characters for a **Text**, within the format, lengths, limits and precision you set. See [Manage your
collection](my-collection.md#fill-in-the-fields) for every type's field.

To add or change properties, see the help page **Manage item types** or **Manage entity types**, depending on what you
manage.
