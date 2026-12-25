---
section: administration
order: 6
permission: view activity log
---

# Activity log

The activity log shows who did what in Omnia: sign-ins, users and their email addresses, settings, item types, items,
entity types and entities. Open it from **Activity**, in the application’s header (on a phone or a tablet, under its
menu button, at the right).

Entries are kept for a year. Those about an item or an entity stay as long as it exists, then follow the same rule once
it’s deleted.

## Reading it

The entries are grouped by day, newest first, with their time at the right, in your browser’s time zone. There are 50 a
page; **Previous** and **Next** move between pages.

Each entry is a sentence that says who did what, like “Demo User added **Dune** `Book`”: the title is in bold, and the
tag after it gives its type. An entry keeps the title of its time, even once the item is renamed or deleted. An entry
recorded before Omnia kept the titles says “an item” or “an entity” instead.

The color of the icon gives the action: green for something added, blue for edited, red for deleted, gray for the rest.

Under the sentence, each changed value has its line:

- the old value is struck through on red, and the new one is on green after an arrow. A value that was added or removed
  shows alone;
- in a text, only the words that changed are colored, unless almost all of it was rewritten. In a list, like the authors
  of a book, only those that changed are; “(new order)” means that they only moved;
- an image shows as **Added**, **Replaced** or **Removed**, without the image itself;
- a gallery shows how many images it gained and lost, like “2 images added, 1 removed”, but not a new order alone;
- a link to another item shows by the title of that item. When it shows on both items, both have an entry, even if only
  one was edited. When an item is deleted, each item that loses its link to it also has an entry;
- an item or an entity just added shows all the values it started with. The entry of a deletion shows none;
- a change made by an [AI assistant](assistants.md) is its user’s, with the name of the assistant under it, like “Through
  Claude”.

## Filtering it

The filters are in a column at the right of the list. On a phone or a tablet, the **Filters** button opens them, and each
active one shows beside it, with a cross that removes it. They apply at once, and an entry must match them all:

- **Log**: **Security**, **Users**, **Settings**, **Item types**, **Items**, **Entity types** or **Entities**.
- **Type**: an item type or an entity type, for what happened to its items or entities, to the type itself and to its
  properties. An item isn’t listed under the types of the entities it links to. A change to a property shared between item
  types is listed under none of them, but adding the property to a type, removing it, or making it required there is
  listed under that type. A deleted type can’t be chosen anymore, but its
  entries stay in the log.
- **Action**, by the color of the icon: **Added** (green), **Edited** (blue), **Deleted** (red) or **Other** (gray),
  like a new order, a merge, a sign-in or a step of an email change.
- **Author**: one user, or **[Console]**.
- **Date**: **Exactly** one day, or **Between** two, both included. Leave **From** or **To** empty for no limit on that
  side. The days are those of your browser’s time zone, like in the list.

**Clear all** removes every filter. The filtered address can be bookmarked or shared with another administrator, who then
sees the same entries, even in another time zone.

## The history of one item or entity

The changes of a single entity also show in [its history](entities.md#see-the-history-of-an-entity), on its row in the
list. As you can read the activity log, you see there who made each change, like “**Edited** by Camille Roy”; the others
don’t. The [history of an item](my-collection.md#see-the-history-of-an-item) opens only for its owner.

## Authors

| Author | Who |
| --- | --- |
| A user’s name | The person signed in, or the person whose sign-in or email link it is |
| **[Console]** | A command run on the server, like `google:configure` or `user:email`, or the disconnection of an AI assistant **Unused for 90 days**, with the **Account** it had access to |

## What is recorded

| Log | Entries |
| --- | --- |
| **Security** | Sign-ins (by code or Google), sign-outs, an [AI assistant](assistants.md) connected or disconnected, every step of an email change, and an email changed from the server. Sign-ins and sign-outs keep the IP address |
| **Users** | A user renamed, or with a new theme or picture (“Visible area of the image changed” when only its frame moved), or their Google account linked |
| **Settings** | The language, Google sign-in or assistants changed |
| **Item types** | A type or a property created, changed, deleted or reordered, and a type’s header, sort title, card layout or validation rules changed (“Header changed”, “Sort title changed”, “Layout changed”, “Validation rules changed”); a deleted type’s entry gives the number of items deleted with it, like “Items deleted with it: 12”. An **Entity** property added or deleted also gives its **Entity type**, **Several values** and the value of each entity, if any. When a change of that value deleted those of items, the entry gives the number of items, like “Values deleted in 12 items”. A property’s format, lengths, limits or precision show as its rules, like “Minimum: 1450, Maximum: 2100”. The default filter of a **Number** or a **Date** shows when it changes, or when it’s **Between** in a property added or deleted. **Filterable** shows when it changes, or when a property added or deleted has another choice than properties of its **Type** usually have. **Sortable** shows when it changes, or when it’s checked in a property added or deleted. A property shared between item types has one entry when it’s created, changed or deleted, not one for each type, unless the change also affects a type’s header, sort title, card or validation rules. Adding it to a type, or removing it from one, has its own entry, and the end of the sharing names the types that kept the property |
| **Items** | An item added, edited or deleted, by its owner. Its entities keep the names they had then, even once renamed, with their values, like “Keanu Reeves (Neo)”. A web address shows after its text, and isn’t a link, like “Publisher’s page (https://example.com)”. The items deleted with their type have no entry each |
| **Entity types** | A type or a property created, changed, deleted or reordered, and a type’s header, sort title, layout or validation rules changed (“Header changed”, “Sort title changed”, “Layout changed”, “Validation rules changed”); a deleted type’s entry gives the number of entities deleted with it. A type that starts or stops allowing an image shows it, and, when turning it off deleted images, their number, like “4 images deleted”. The rules, **Filterable**, the default filter and **Sortable** of a property, and what an **Entity** property links to, show as for an item type, and a change that deleted the values of linked entities gives the number of entities that lost some, like “Values deleted in 3 entities” |
| **Entities** | An entity added or edited, by any user, or deleted, by an administrator. Entities it links to keep the names they had then. An entity whose name follows from another one has no entry when that one changes. Two entities merged by an administrator have a single entry, like “Demo User merged **J.R.R. Tolkien** with **Tolkien, J. R. R.**”, with the number of items and entities changed; these have no entry each. The entities deleted with their type have no entry each |

Some things are never recorded:

- secrets: the Google client secret never appears, only that one was saved;
- the setup of Omnia, with its setup tokens and its first administrator;
- refused sign-ins, which are in the server’s logs instead;
- sign-ins remembered by the browser, and a Google sign-in cancelled by its user;
- the order each user chooses for their lists, and the views they save, rename or delete.
