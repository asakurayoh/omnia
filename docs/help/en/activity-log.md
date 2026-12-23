---
section: administration
order: 6
permission: view activity log
---

# Activity log

The activity log shows who did what in Omnia: sign-ins, users and their email addresses, settings, item types, items,
entity types and entities. Open it from **Activity**, in the application’s header (on a phone or a tablet, under its
menu button, at the left). Entries are kept for a year.

## Reading it

The table lists the entries newest first, 50 a page; **Previous** and **Next** move between pages. Each row gives:

| Column | Description |
| --- | --- |
| **When** | The date and time |
| **Who** | The user who did it, or one of the authors below |
| **What** | A sentence about what happened, with the values that changed and other details under it |

Two filters above the table narrow it down, at once:

- **Log**: **Security**, **Users**, **Settings**, **Item types**, **Items**, **Entity types** or **Entities**.
- **Author**: one user, or one of the authors in brackets.

The filtered address can be bookmarked or shared with another administrator.

## Authors

| Author | Who |
| --- | --- |
| A user’s name | The person signed in, or the person whose sign-in or email link it is |
| **[Setup]** | The setup page, which created the first administrator |
| **[Console]** | A command run on the server, like `setup:token`, `google:configure` or `user:email` |
| **[Visitor]** | Someone not signed in, for a refused sign-in |
| **[Dev toolbar]** | The dev toolbar, shortcuts for developers; never on a production server |

## What is recorded

| Log | Entries |
| --- | --- |
| **Security** | Sign-ins (by code or Google), refused sign-ins with the address tried and the reason, sign-outs, setup and setup tokens, every step of an email change, and an email changed from the server. Sign-ins, refusals and sign-outs keep the IP address |
| **Users** | A user created, renamed or with a new theme, like “Theme: System → Dark”, or their Google account linked |
| **Settings** | The language or Google sign-in changed |
| **Item types** | A type or a property created, changed, deleted or reordered, and a type’s header or card layout changed (“Header changed”, “Layout changed”); a deleted type’s entry gives the number of items deleted with it, like “Items deleted with it: 12”. An **Entity** property added or deleted also gives its **Entity type**, **Several values** and the value of each entity, if any. When a change of that value deleted those of items, the entry gives the number of items, like “Values deleted in 12 items”. A property’s format, lengths or limits show as its rules, like “Rules: — → Minimum: 1450, Maximum: 2100”. The default filter of a **Number** shows when it changes, or when it’s **Between** in a property added or deleted, like “Default filter: Exactly → Between”. A property shared between item types has one entry when it’s created, changed or deleted, not one for each type, unless the change also affects a type’s header or card. Adding it to a type, or removing it from one, has its own entry, and the end of the sharing names the types that kept the property |
| **Items** | An item added, edited or deleted, by its owner, like “Added a book”, with the values that changed, and “Image: added”, “Image: replaced” or “Image: removed”, without showing the image. Its entities keep the names they had then, like “Author: — → Frank Herbert”, even once renamed, with their values, like “Actors: Keanu Reeves → Keanu Reeves (Neo)”. A web address shows after its text, and isn’t a link, like “Website: — → Publisher’s page (https://example.com)”. The items deleted with their type have no entry each |
| **Entity types** | A type or a property created, changed, deleted or reordered, and a type’s header or layout changed (“Header changed”, “Layout changed”); a deleted type’s entry gives the number of entities deleted with it. A type that starts or stops allowing an image shows it, like “Allow an image: Yes → No”, and, when turning it off deleted images, their number, like “4 images deleted”. The rules and the default filter of a property, and what an **Entity** property links to, show as for an item type, and a change that deleted the values of linked entities gives the number of entities that lost some, like “Values deleted in 3 entities” |
| **Entities** | An entity added or edited, by any user, or deleted, by an administrator, like “Added an author”, with the values that changed, and “Image: added”, “Image: replaced” or “Image: removed”, without showing the image. Entities it links to keep the names they had then. An entity whose name follows from another one has no entry when that one changes. The entities deleted with their type have no entry each |

Some things are never recorded:

- secrets: the Google client secret and the setup token never appear, only that one was saved or generated;
- refused sign-ins past a limit, so that nobody can fill the log: after 5 wrong codes in an hour for an address, and
  past 20 refusals an hour from one IP address;
- sign-ins remembered by the browser, and a Google sign-in cancelled by its user.
