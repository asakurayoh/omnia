---
section: using
order: 1
---

# Item types, properties and items

Omnia is meant to catalogue any kind of collection: books, records, figurines, board games, or anything else you
collect. It doesn’t know in advance what you collect, so you describe it first, with item types and their properties.

Then each user adds their items, the things they own, to their collection.

## Item types

An **item type** is a kind of thing you collect, like books or records. It has a name in the singular and in the
plural, so that Omnia can say “1 book” and “3 books”. Because Omnia also speaks French, it knows the type’s gender in
French, to write « Nouveau livre » but « Nouvelle figurine ».

Each item type also has a **slug**: a short name in lowercase letters, digits and hyphens, like `comic-books`. It
identifies the type in addresses and stays the same when you rename the type.

## Properties

The **properties** of an item type are the fields that describe one item of that type. Books might have an author, a
number of pages and whether you have read them; records might have an artist and a speed. Each property has a label, a
slug and a type (text, long text, number, yes/no, date, link, gallery, entity or item), and may be required.
Some can also depend on each other, like a book that needs a title or a series.

Defining the properties once, on the type, keeps the items of that type consistent: every book has the same fields, in
the same order.

A property that several types need, like a year for books, records and films, can be **shared**: you define it once, and
each of these types uses it. Changing its label or its limits then changes it everywhere. Each type still decides
whether it is required and where it shows.

The type also chooses the properties that make the **header** of its items, their title and subtitle, like a book’s
title with its author below. The header names each item, at the top of its page and in lists. Its **card layout**
chooses which other properties an item’s card shows under the header, and where, like a book’s publisher and summary.

## Items and collections

An **item** is one thing you own, like a particular book, with values for the properties of its type: its title, its
author, whether you have read it. Required properties always have a value; the others may stay empty. Your
**collection** is all your items, and other users don’t see it. You add, edit and delete them under **My collection**,
as [Manage your collection](my-collection.md) explains.

### Link items to each other

An item can link to other items of your collection, like a book to its sequel or a film to the book it comes from. It
takes a property of the **Item** type, which an administrator adds to the item type. The link can show on one of the two
items only, or on both: “Dune Messiah” is the sequel to “Dune”, and “Dune” the prequel to “Dune Messiah”.

## Entity types and entities

An **entity type** describes what your items refer to, rather than what you own: people, companies or places, like
authors or publishers. An **entity** is one of them, like Frank Herbert.

An entity type works like an item type: it has names, a gender in French, a slug, properties, and a header that makes
the title and the subtitle of its entities, like an author’s name with their nationality below. Its layout is simpler: a
single list of the properties an entity’s card shows under the header, like a birth year then a biography.

Entities are shared, unlike items: one Frank Herbert serves everyone. Every user adds and edits them, and only
administrators delete or merge them, as [Add and edit entities](entities.md) explains.

### Link items to entities

A property of an item type can hold a text or link to entities. An author typed as text is typed again on each book,
with its own spelling. As an entity, everyone chooses the same Frank Herbert, and renaming him changes his name on every
book. Text suits what items don’t share, like a reference.

Entities can link to other entities the same way, like a publisher to its country.

## Who defines what

Administrators create item types and entity types, with their properties, under **Item types** and **Entity types**, in
the application’s header (on a phone or a tablet, under its menu button, at the right); their help pages **Manage item
types** and **Manage entity types** explain how. The account created when Omnia is set up is an administrator with every
permission: it manages item types, entity types and settings, and reads the activity log.
