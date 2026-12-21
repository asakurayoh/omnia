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
slug and a type (text, long text, number, or yes/no), and may be required.

Defining the properties once, on the type, keeps the items of that type consistent: every book has the same fields, in
the same order.

The type also chooses the properties that make the **header** of its items, their title and subtitle, like a book’s
title with its author below. The header names each item, at the top of its page and in lists. Its **card layout**
chooses which other properties an item’s card shows under the header, and where, like a book’s publisher and summary.

## Items and collections

An **item** is one thing you own, like a particular book, with values for the properties of its type: its title, its
author, whether you have read it. Required properties always have a value; the others may stay empty. Your
**collection** is all your items, and other users don’t see it. You add, edit and delete them under **My collection**,
as [Manage your collection](my-collection.md) explains.

## Who defines what

Administrators create item types and their properties under **Item types**, in the application’s header (on a phone,
under its menu button, at the left); their help page **Manage item types** explains how. The account created when Omnia
is set up is an administrator with every permission: it manages item types and settings, and reads the activity log.
