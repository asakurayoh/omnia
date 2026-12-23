---
section: administration
order: 2
permission: manage entity types
---

# Manage entity types

Entity types describe the people, companies or places your items refer to, like authors or publishers. Manage them from
**Entity types**, in the application’s header (on a phone or a tablet, under its menu button, at the left). Each type
shows as a card with its name and its number of properties. To learn what types and properties are for, see [Item types,
properties and items](concepts.md#entity-types-and-entities).

Each type has its own page, in the header’s **Entities** menu, where every user adds and edits its entities: see
[Add and edit entities](entities.md).

## Create an entity type

1. Select **New entity type**, or **Create an entity type** when there is none yet.
2. Fill in the definition:
   - **Singular name** and **Plural name**, like `Author` and `Authors`. Omnia suggests the plural; when English and
     French rules disagree, it offers both.
   - **Gender in French**, so French text agrees with the name, like « Nouvel auteur ».
   - **Slug**, which follows the plural until you change it. It is lowercase letters and digits, in words joined by
     single hyphens, like `comic-artists`. It is unique among entity types, and makes the address of the type’s page,
     like `/entities/authors`.
   - **Allow an image**, so that each entity of the type can have one, like an author’s portrait or a publisher’s logo.
     It is off at first.
3. Select **Properties →**. If another entity type already uses the slug, Omnia says so here.
4. Add at least one property: select **Add a property**, fill in its **Label**, its **Type** and whether it is
   **Required**, then select **Add**. A **Text** can ask for an ISBN or a barcode, and a **Number** can have limits. The
   fields are described in [Property types](property-kinds.md). Drag the properties by their grip to order them.
5. Select **Header →**.
6. Check how entities of this type will be named. Omnia suggests a header that suits most types; change it if needed, as
   described in [Set up the header](#set-up-the-header).
7. Select **Layout →**.
8. Choose which properties an entity’s card shows under its header, as described in
   [Choose the displayed properties](#choose-the-displayed-properties). Every property starts in **Available
   properties**: if you leave them there, the cards show only their header.
9. Select **Create**.

You can go back a step at any time without losing what you filled in. A property you remove leaves the header and the
card; one you change to **Long text**, **Yes/No** or **Link** leaves the header only. When no template is left, the
suggested header comes back. A property you add goes to **Available properties**.

## Set up the header

The header names each entity: it chooses which properties make its title and its subtitle. It is a list of
**templates**: Omnia uses the first one whose properties all have a value, so the next ones take over for entities with
missing values. You set it up in the third step of [creating a type](#create-an-entity-type), or later with
**Configure** then **Header**, on its card.

For example, authors with two templates:

| Template | Title | Subtitle | Frank Herbert shows |
| --- | --- | --- | --- |
| 1 | Name | Nationality | Frank Herbert<br>American |
| 2 | Name | | Frank Herbert |

With his nationality empty, he would use template 2. When no template can be used, the entity shows “Untitled author”.

- **Add a property**, in a template’s **Title** or **Subtitle**, lists the **Text** and **Number** properties the
  template doesn’t use yet. The title needs at least one; the subtitle may stay empty.
- Drag a property by its grip to reorder it, or to move it to the other zone of the same template. Select its × to
  remove it.
- The sliders icon on a property adds text around its value: a **Prefix**, a **Suffix**, or both, like `(` and `)`
  around a year. Each holds up to 20 characters, spaces included. Omnia already puts a space between two values. Under
  **Display**, **Secondary** makes the value smaller and paler, with its prefix and suffix, in the list of entities and
  in the **Preview**; in a subtitle, already pale, it only gets smaller. **Normal** is the default.
- **Generate fallbacks** adds, after a template, copies of it without one or more of its optional properties. **Add a
  template** adds an empty one. A template’s buttons duplicate it or delete it. A type holds up to 100 templates. Drag
  the templates by their grip: Omnia tries them from top to bottom.
- **Subtitle position** puts every subtitle below the title, the default, or above it.
- **Preview** shows an entity with example values. Check a property under **Simulate empty** to see which template takes
  over without it.

When the last template has an optional property, a warning says that some entities may show “Untitled author”: generate
its fallbacks, or end the list with a template made only of required properties. If the type has only **Long text**,
**Yes/No** and **Link** properties, no property can be the title: add a **Text** or **Number** property.

## Choose the displayed properties

The **Layout** step and dialog choose which properties an entity’s card shows under its header, and in which order. They
have two parts:

- **Available properties**, first: the properties the card doesn’t show. A property left there still shows in the header
  if a template uses it.
- **Card**: a card with a strip standing for its header, then the list of the properties it shows.

Drag a property by its grip from **Available properties** into the card, or back; drag it within the card to reorder it.
With the keyboard, move to its grip with Tab, press Space or Enter to pick it up, move it with the up and down arrow
keys, then press Space or Enter to drop it, or Escape to cancel.

The card shows the properties in the order of the list, those with a value only. A **Long text** goes under its label;
the others sit beside theirs. Select **Preview**, at the right of **Card**, to see a card with example values.

## Change an entity type

On the type’s card, **Edit** opens its definition: names, gender, slug and image. Renaming a type keeps its slug: change
the slug yourself if needed. A new slug changes the address of the type’s page: links to the old one stop working.

You can turn **Allow an image** on or off at any time. Turning it off deletes the images that the type’s entities have.
When there are some, Omnia first says how many: select **Turn off and delete** to go on, or **Cancel** to go back to the
form. Deleted images can’t be recovered.

The card’s **Configure** menu opens **Properties**, **Header** and **Layout**, each in its own dialog. Nothing changes
until you select **Save**, which stays disabled until you change something.

A property that entities have a value for can’t be deleted, nor change type: a small dialog says how many use it. You
can still rename it.

When you delete a property that the header uses, or change its type to **Long text**, **Yes/No** or **Link**, which
can’t be in a title or a subtitle:

- If the property is the whole title of a template, Omnia refuses in a small dialog that names the templates. Select
  **OK**, add another property to their titles in **Header**, then try again.
- Otherwise, the dialog warns that saving also removes the property from the templates where it appears. Templates that
  become identical are merged into one.

An item type can also show the property, in its header or on its cards, like the nationality of an author under the
title of a book. When you delete such a property, or change its type to **Long text**, **Yes/No** or **Link**, Omnia
names these item types when you save. Select **Save and remove** to take the property out of them too, or **Cancel** to
go back to the properties.

A property you delete leaves the entity’s card too. A property you rename, or whose type you change, stays on it.

Changing the header, or the format of a property in it, renames the type’s entities at once, and their list follows the
new alphabetical order. The items that show them follow too.

## Reorder the entity types

Drag a card by its grip to move it. The new order is saved at once. The **Entities** menu follows it.

## Delete an entity type

Select the card’s delete button (the bin), then **Delete**. Its properties and its entities are deleted
too, for every user: the confirmation says how many entities go. This can’t be undone.

If a property of an item type links to the entity type, or uses it for the value of each entity, Omnia refuses: a small
dialog names the item types. Select **OK**. To delete the type all the same, someone who manages item types must first
change these properties:

- When a property links to the type, delete it, or change its **Type** or its **Entity type**. This is possible only
  once no item, in anyone’s collection, has a value for it.
- When a property uses the type only for the value of each entity, uncheck **Associate a value with each entity**, or
  change the **Value kind** or its **Entity type**. This is possible at any time, but deletes the values already filled
  in.

A property shared between item types can also link to the type, or use it for the value of each entity, even when none
of them has the property. In that case, someone who manages item types must change it or delete it in **Shared
properties**, on the **Item types** page.
