---
section: administration
order: 2
permission: manage entity types
---

# Manage entity types

Entity types describe the people, companies or places your items refer to, like authors or publishers. Manage them from
**Entity types**, in the application’s header (on a phone or a tablet, under its menu button, at the right). Each type
shows as a card with its name and its number of properties. To learn what types and properties are for, see [Item types,
properties and items](concepts.md#entity-types-and-entities).

Each type has its own page, which its card opens from **Entities**, in the header. Every user adds and edits its
entities there: see [Add and edit entities](entities.md).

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
   - **Dedicated page**, so that each entity of the type has [its own page](entities.md#open-the-page-of-an-entity),
     with its properties and what uses it. It is off at first.
3. Select **Properties →**. If another entity type already uses the slug, Omnia says so here.
4. Add at least one property: select **Add a property**, fill in its **Label**, its **Type** and whether it is
   **Required**, then select **Add**. A **Text** can ask for an ISBN or a barcode, a **Number** can have limits, and a
   **Date** can always be a year, a month or a day. An **Entity** also asks for its **Entity type**. The fields are
   described in [Property types](property-kinds.md). Drag the properties by their grip to order them. **Validation
   rules**, under the list, is for what they require of each other: see [Make properties depend on each
   other](#make-properties-depend-on-each-other).
5. Select **Header →**.
6. Check how entities of this type will be named. Omnia suggests a header that suits most types; change it if needed, as
   described in [Set up the header](#set-up-the-header).
7. Select **Layout →**.
8. Choose which properties an entity’s card shows under its header, as described in
   [Choose the displayed properties](#choose-the-displayed-properties). Every property starts in **Available
   properties**: if you leave them there, the cards show only their header.
9. Select **Create**.

You can go back a step at any time without losing what you filled in. A property you remove leaves the header and the
card; one you change to **Long text**, **Yes/No**, **Link** or **Gallery** leaves the header only. The fields chosen for
an **Entity** go when its **Entity type** changes. When no template is left, the suggested header comes back. A property
you add goes to **Available properties**.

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

- **Add a property**, in a template’s **Title** or **Subtitle**, lists the **Text**, **Number**, **Date** and **Entity**
  properties the template doesn’t use yet, except an **Entity** property that links to the type itself. The title needs
  at least one; the subtitle may stay empty.
- Drag a property by its grip to reorder it, or to move it to the other zone of the same template. Select its × to
  remove it.
- The sliders icon on a property adds text around its value: a **Prefix**, a **Suffix**, or both, like `(` and `)`
  around a year. Each holds up to 20 characters, spaces included. Omnia already puts a space between two values. Under
  **Display**, **Secondary** makes the value smaller and paler, with its prefix and suffix, in the list of entities and
  in the **Preview**; in a subtitle, already pale, it only gets smaller. **Normal** is the default.
- **Generate fallbacks** adds, after a template, copies of it without one or more of its optional properties. **Add a
  template** adds an empty one, which is removed when you save if it still has no property. A template’s buttons
  duplicate it or delete it. A type holds up to 100 templates. Drag the templates by their grip: Omnia tries them from
  top to bottom.
- **Subtitle position** puts every subtitle below the title, the default, or above it.
- **Preview** shows an entity with example values. Check a property under **Simulate empty** to see which template takes
  over without it.
- An **Entity** property shows the title of its entity, or the fields you choose (see [Link entities to other
  entities](#link-entities-to-other-entities)).

When the last template has an optional property, a warning says that some entities may show “Untitled author”: generate
its fallbacks, or end the list with a template made only of required properties. If the type has only **Long text**,
**Yes/No**, **Link** and **Gallery** properties, no property can be the title: add a **Text**, **Number** or **Date**
property, or an **Entity** that links to another type.

## Make properties depend on each other

**Required** asks for a property on its own. A **validation rule** ties several together, like an author who needs a
name or a pseudonym.

1. On the type’s card, select **Configure**, then **Properties**. When you create a type, you are there at the second
   step.
2. Under the list, select **Validation rules**. Its number says how many the type has, or **None**.
3. Select **Add a rule**, then choose the **Rule**:

   | Rule | What it asks | Example |
   | --- | --- | --- |
   | **At least one** | One or more of the properties you check have a value | A name or a pseudonym |
   | **Required when** | The properties you check have a value when another one meets a condition | The date of death, when **Deceased** is **Yes** |
   | **At most one** | No more than one of the properties you check has a value | A nationality or an “unknown” note, never both |
   | **In order** | A **Number** is not above another one. They can be equal, or left empty | The first year of activity is not above the last |

4. Fill in the rest. For **Required when**, choose the property under **When**, then its **Condition**: **Has a value**
   or **Has no value** and, for a **Yes/No**, **Is Yes** or **Is No**. The rule shows as a sentence under the fields.
5. Select **Add**. In the list, the pencil edits a rule and the bin deletes it. A type holds up to 100 rules.
6. Close the list, then select **Save** in **Properties**: the rules are saved with the properties, and **Cancel** drops
   their changes too.

`0` and **No** count as a value, unlike **Not set**. A **Gallery** has one once it has an image. The rules apply
wherever an entity is added, even from the form of an item. A new rule changes no entity: one that breaks it must be
corrected the next time someone saves it. [Fill in the fields](my-collection.md#when-fields-depend-on-each-other) shows
what users see.

**If the name is no longer required,** the header needs a template for each property that can stand in for it: with “a
name or a pseudonym”, one whose title is **Name**, then one whose title is **Pseudonym**. Otherwise, an author with only
a pseudonym shows as “Untitled author”.

## Choose what the lists sort by

By default, the entities of a type follow their title, then their subtitle, in their list and when someone chooses one
in a form. To sort them another way, like authors by last name while the cards show “Frank Herbert”, choose a sort
title. It only sorts: no card shows it.

1. On the type’s card, select **Configure**, then **Sort title**.
2. Under **Sort by**, select **Custom**. The first time, the list has the properties of the title and the subtitle of
   the header’s first template, each on its own line, except those that a sort title can’t have.
3. Select the **+** of a line to add a property to it, or **Add a line**. A property can be there only once, and a sort
   title holds up to 100 lines. The × of a property removes it from its line, and the bin deletes the whole line.
4. Drag the lines by their grip to reorder them, and the properties within a line or to another one. With the keyboard,
   move to the grip with Tab, press Space or Enter to pick it up, move it with the arrow keys, then press Space or Enter
   to drop it, or Escape to cancel.
5. Select **Save**. The lines without a property are removed, and the entities move at once.

The first line sorts the entities, and each of the next ones decides between those that are still equal. A line counts
only when all its properties have a value; otherwise, it’s skipped. When no line is complete, the entity follows its
title, then its subtitle. To go back to that order for all of them, select **Title, then subtitle**, then **Save**.

You can use the **Text**, **Number**, **Date** and **Yes/No** properties, even those that aren’t **Sortable**, and an
**Entity** without **Several values**, which counts by the sort title of its own type.

What links to these entities follows too: books sorted by their author use the sort title of the authors. As with a
title, a sort title can’t depend on itself: a property that links to entities of its own type isn’t offered, and one
that would make two sort titles need each other is refused, with a message that names it.

## Link entities to other entities

A property can link the entities of a type to those of another, like a publisher to its country, or to those of the same
type, like a publisher to the one that owns it. Rename the country once, and every publisher follows.

1. On the card of the type that needs the link, like **Publishers**, select **Configure**, then **Properties**.
2. Add a property with the type **Entity**, and choose its **Entity type**, like **Countries**. Create that type first
   if it doesn’t exist.
3. If an entity can have more than one, check **Several values**. You can then [associate a
   value](property-kinds.md#a-value-for-each-entity) with each, like the year a publisher opened in each country.
4. Select **Add**, then **Save**.

To show it in the header, like “United Kingdom · Europe” under Gollancz, add the property to the **Subtitle**, then
select its sliders icon. **Add a field** lists the **Text**, **Number** and **Date** properties of the country: choose
its Name, then its Continent with the prefix `· `. An entity shows only the fields it has a value for; with none, it
shows its title. On the card, in **Layout**, the sliders icon does the same.

The title of an entity can’t depend on itself:

- A property that links to entities of its own type isn’t offered in the header. It can still be in the form and on the
  card. It can’t be added while you create the type: add it afterwards, from **Properties**.
- A property that would make two titles need each other is refused when you save, with a message that names it. For
  example, publishers can’t be named by their country when countries are named by a publisher. Take one of the two
  properties out of its **Title**: a **Subtitle** can keep it.

A **Text** property isn’t converted. To replace a Country typed as text, add an **Entity** property, with another
**Slug**. In each entity, choose the country and empty the text, then delete the **Text** property. If the text is
**Required**, uncheck that first.

## Choose the displayed properties

The **Layout** step and dialog choose which properties an entity’s card shows under its header, and in which order. Its
[dedicated page](entities.md#open-the-page-of-an-entity) shows the same ones or, when the card has none, all those with
a value. They have two parts:

- **Available properties**, first: the properties the card doesn’t show. A property left there still shows in the header
  if a template uses it.
- **Card**: a card with a strip standing for its header, then the list of the properties it shows.

Drag a property by its grip from **Available properties** into the card, or back; drag it within the card to reorder it.
With the keyboard, move to its grip with Tab, press Space or Enter to pick it up, move it with the up and down arrow
keys, then press Space or Enter to drop it, or Escape to cancel.

The card shows the properties in the order of the list, those with a value only. A **Long text** and a **Gallery** go
under their label; the others sit beside theirs. Select **Preview**, at the right of **Card**, to see a card with
example values.

## Change an entity type

On the type’s card, **Edit** opens its definition: names, gender, slug, image and dedicated page. Renaming a type keeps
its slug: change the slug yourself if needed. A new slug changes the address of the type’s page: links to the old one
stop working.

You can turn **Allow an image** on or off at any time. Turning it off deletes the images that the type’s entities have,
but not those of their galleries. When any entity has one, Omnia first says how many images go: select **Turn off and
delete** to go on, or **Cancel** to go back to the form. If that number has grown in the meantime, nothing is saved and
Omnia asks again with the new one. Deleted images can’t be recovered.

You can turn **Dedicated page** on or off at any time too. Turning it off deletes nothing: the pages of the entities,
and the links to them, come back when you turn it on again.

The card’s **Configure** menu opens **Properties**, **Header**, **Sort title** and **Layout**, each in its own dialog.
Nothing changes until you select **Save**, which stays disabled until you change something.

A property that entities have a value for can’t be deleted, unless it’s a **Gallery** (see below), nor change **Type**
or **Entity type**: a small dialog says how many use it. You can still rename it. **Several values** can’t be unchecked
either while an entity has more than one, and the **Precision** of a **Date** can’t be fixed while entities have dates
with another one.

When you uncheck **Associate a value with each entity** or **Several values**, or change the value’s **Value kind** or
**Entity type**, the values already filled in no longer fit. When you save the properties, Omnia says how many entities
have some: select **Save and delete** to delete these values, or **Cancel** to go back to the properties. If that number
has grown in the meantime, nothing is saved and Omnia asks again with the new one. The entities stay linked. Deleted
values can’t be recovered.

You can delete a **Gallery** even while entities have images in it. When you save the properties, Omnia says how many
images go: select **Save and delete** to delete them, or **Cancel** to go back to the properties. Deleted images can’t
be recovered.

When you delete a property that the header uses, or change it so that it can’t be in a title or a subtitle, because its
type becomes **Long text**, **Yes/No**, **Link** or **Gallery**, or because it now links to its own entity type:

- If the property is the whole title of a template, Omnia refuses in a small dialog that names the templates. Select
  **OK**, add another property to their titles in **Header**, then try again.
- Otherwise, the dialog warns that saving also removes the property from the templates where it appears. Templates that
  become identical are merged into one.

An item type, or another entity type, can also show the property, in its header or on its cards, like the nationality of
an author under the title of a book. When you delete such a property, or change its type to anything but **Text**,
**Number** or **Date**, Omnia names these types when you save. Select **Save and remove** to take the property out of
them too, or **Cancel** to go back to the properties.

A property you delete, or change to a type that doesn’t fit, also leaves the [validation
rules](#make-properties-depend-on-each-other) that name it. A rule left with too few properties, or without the property
under **When**, is deleted. The dialog warns you before you save.

A property you delete leaves the entity’s card too. A property you rename, or whose type you change, stays on it.

A property leaves the sort title when you delete it, change its type to **Long text**, **Link** or **Gallery**, check
**Several values** or link it to its own entity type. The dialog warns you before you save.

Changing the header, or the format of a property in it, renames the type’s entities at once, and their list follows
their new titles, unless a [sort title](#choose-what-the-lists-sort-by) orders it another way. The items and the other
entities that show them follow too.

## Reorder the entity types

Drag a card by its grip to move it. The new order is saved at once. The **Entities** page follows it.

## Delete an entity type

Select the card’s delete button (the bin), then **Delete**. Its properties and its entities are deleted
too, for every user: the confirmation says how many entities go. This can’t be undone.

If a property of an item type or of another entity type links to it, or uses it for the value of each entity, Omnia
refuses: a small dialog names the types. A property of the type itself doesn’t count. Select **OK**. To delete the type
all the same, someone who manages these types must first change these properties:

- When a property links to the type, delete it, or change its **Type** or its **Entity type**. This is possible only
  once no item, in anyone’s collection, and no entity has a value for it.
- When a property uses the type only for the value of each entity, uncheck **Associate a value with each entity**, or
  change the **Value kind** or its **Entity type**. This is possible at any time, but deletes the values already filled
  in.

A property shared between item types can also link to the type, or use it for the value of each entity, even when none
of them has the property. In that case, someone who manages item types must change it or delete it in **Shared
properties**, on the **Item types** page.
