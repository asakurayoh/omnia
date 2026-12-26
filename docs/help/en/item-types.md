---
section: administration
order: 1
permission: manage item types
---

# Manage item types

Item types are managed from **Item types**, in the application’s header (on a phone or a tablet, under its menu button,
at the right). Each type shows as a card with its name and its number of properties. To learn what types and properties
are for, see [Item types, properties and items](concepts.md).

## Create an item type

1. Select **New item type**, or **Create an item type** when there is none yet.
2. Fill in the definition:
   - **Singular name** and **Plural name**, like `Figurine` and `Figurines`. Omnia suggests the plural; when English
     and French rules disagree, it offers both.
   - **Gender in French**, so French text agrees with the name, like « Nouvelle figurine ».
   - **Slug**, which follows the plural until you change it. It is lowercase letters and digits, in words joined by
     single hyphens, like `comic-books`. It is unique among item types, and makes the address of the type’s page in
     everyone’s collection, like `/collection/books`.
3. Select **Properties →**. If the slug is already used, Omnia says so here.
4. Add at least one property: select **Add a property**, fill in its **Label**, its **Type** and whether it is
   **Required**, then select **Add**. An **Entity**, like a book’s author, also asks for its **Entity type** and whether
   it takes **Several values**, each with a value of its own or not, like the role of each actor in a film. An **Item**,
   like the book that another one follows, asks for its **Item types**: choose **All item types** to link to the type
   you are creating, or add the property once it’s created. A **Text** can ask for an ISBN or a barcode, a **Number**
   can have limits, and a **Date** can always be a year, a month or a day. The fields are described in [Property
   types](property-kinds.md). Drag the properties by their grip to order them. **Add a shared property** shows when
   there is one to add: see [Share a property between item types](#share-a-property-between-item-types). **Validation
   rules**, under the list, is for what the properties require of each other: see [Make properties depend on each
   other](#make-properties-depend-on-each-other).
5. Select **Header →**.
6. Check how items of this type will show. Omnia suggests a header that suits most types; change it if needed, as
   described in [Set up the header](#set-up-the-header).
7. Select **Layout →**.
8. Choose which properties an item’s card shows under its header, and where, as described in
   [Set up the card layout](#set-up-the-card-layout). Every property starts in **Available properties**: if you leave
   them there, the cards show only their header.
9. Select **Create**.

If you go back to **Properties** and remove a property, or change its type to **Long text**, **Yes/No**, **Link**,
**Gallery** or **Item**, the header drops it; when no template is left, the suggested header comes back. The header also
drops the [fields chosen for an entity](#choose-what-shows-of-an-entity) when the property no longer links to the same
**Entity type**, and so does the card layout. The card layout keeps its properties where you put them, even renamed: a
property you remove leaves the card, and a property you add goes to **Available properties**.

## Make properties depend on each other

**Required** asks for a property on its own. A **validation rule** ties several together, like a book that needs a title
or a series, or a volume that is required once the series is filled in.

1. On the type’s card, select **Configure**, then **Properties**. When you create a type, you are there at the second
   step.
2. Under the list, select **Validation rules**. Its number says how many the type has, or **None**.
3. Select **Add a rule**, then choose the **Rule**:

   | Rule | What it asks | Example |
   | --- | --- | --- |
   | **At least one** | One or more of the properties you check have a value | A title or a series |
   | **Required when** | The properties you check have a value when another one meets a condition | The volume, when the series has a value |
   | **At most one** | No more than one of the properties you check has a value | A publisher or a “self-published” note, never both |
   | **In order** | A **Number** is not above another one. They can be equal, or left empty | The minimum number of players is not above the maximum |

4. Fill in the rest. For **Required when**, choose the property under **When**, then its **Condition**: **Has a value**
   or **Has no value** and, for a **Yes/No**, **Is Yes** or **Is No**. The rule shows as a sentence under the fields.
5. Select **Add**. In the list, the pencil edits a rule and the bin deletes it. A type holds up to 100 rules.
6. Close the list, then select **Save** in **Properties**: the rules are saved with the properties, and **Cancel** drops
   their changes too.

What counts as a value:

- `0` and **No** do. A **Yes/No** left on **Not set** doesn’t.
- A **Gallery** has a value once it has an image, and a **Date** as soon as it has a year.
- An **Item** can’t be in a rule, since deleting an item removes the links to it.

A new rule changes no item. One that breaks it stays as it is until someone saves it again, and must then be corrected.
[Fill in the fields](my-collection.md#when-fields-depend-on-each-other) shows what users see.

When you delete a property, or change its **Type** to one that a rule can’t use, it leaves the rules that name it. A
rule left with too few properties is deleted, and so is a **Required when** whose property under **When** is gone or no
longer fits its condition. The **Properties** dialog says so before you save.

**If the title is no longer required,** the header needs a template for each property that can stand in for it: with “a
title or a series”, one whose title is **Title**, then one whose title is **Series**. Otherwise, a book with only a
series shows as “Untitled book”.

## Set up the header

The header names each item: it chooses which properties make the item’s title and subtitle, shown at the top of its
page, and in lists and pickers. The step and the **Header** dialog recall it under their title. The header is a list
of **templates**: Omnia uses the first one whose properties all have a value, so the next ones take over for items with
missing values. You set it up in the third step of [creating a type](#create-an-item-type), or later with **Configure**
then **Header**, on its card.

For example, books with three templates:

| Template | Title | Subtitle | Dune shows |
| --- | --- | --- | --- |
| 1 | Title | Author, Year between `(` and `)` | Dune<br>Frank Herbert (1965) |
| 2 | Title | Author | Dune<br>Frank Herbert |
| 3 | Title | | Dune |

Dune uses template 1. With its year empty, it would use template 2; with its author empty too, template 3. When no
template can be used, the item shows “Untitled book”.

### Choose the properties of a template

Each template has two zones, **Title** and **Subtitle**.

- To add a property to a zone, select **Add a property** in that zone, then choose one. The menu lists only the
  properties the zone can still take: **Text**, **Number**, **Date** and **Entity** properties (see [Property
  types](property-kinds.md)) that the template doesn’t use yet, since each one appears once per template. When none is
  left, the button is disabled.
- The title needs at least one property. The subtitle may stay empty.
- To remove a property, select its ×. To reorder them, drag them by their grip.
- To move a property to the other zone of the same template, drag it by its grip into that zone. Dropped on a property,
  it takes its place among them; dropped on the zone’s free space, or into an empty zone, it goes at the end. The zone’s
  outline turns solid while the property is in it. The property keeps its prefix, suffix, display and fields. Dropped
  outside its template, it goes back to where it was. A template with a single property has nothing to move, so its grip
  is greyed out.

Omnia puts a space between the values of a zone, like “Frank Herbert 1965”.

### Add a prefix or a suffix

On a property in a zone, select the sliders icon before its × (**Prefix, suffix and display of Year** for Year), then
fill in its **Prefix**, its **Suffix**, or both: `(` and `)` around a year, `Vol. ` before a volume number, or `,` after
an author. They show only with the value, and only in that zone of that template: the same property can have others
elsewhere. Each holds up to 20 characters, spaces included. The property shows them around its name, each space as ␣.

Omnia already separates the values with a space; put any other punctuation in the prefixes and suffixes. A prefix that
starts with a space, or a suffix that ends with one, replaces that space rather than adding another.

### Choose what shows of an entity

By default, an **Entity** property, like the author of a book, shows the title of each entity. You can show other
properties of it instead, each with its own prefix, suffix and display. For example, with the Name of a book’s authors,
then their Nationality with the prefix `· `, Good Omens shows “Terry Pratchett · British, Neil Gaiman · British”.

1. On the property in its zone, select the sliders icon.
2. Select **Add a field**, then choose a property. The menu lists the **Text**, **Number** and **Date** properties of
   the entity type that aren’t there yet.
3. Fill in its **Prefix** and its **Suffix** if needed. The button with two letters A, before its ×, makes the field
   smaller and paler.
4. Drag the fields by their grip to order them. The example under the list shows the result.

- An entity shows only the fields it has a value for. With none, it shows its title. The fields never change which
  template is used.
- The prefix and suffix under **Around all the authors** go once around the whole list, like `by ` before the first
  author. A property without **Several values** says **Around the value** instead.
- With fields, each one has its own display, so **Display** disappears for the property as a whole. Remove every field
  to go back to the titles.
- When someone changes an entity, like an author’s nationality, every item that shows it follows.
- The fields are only for that zone of that template: choose them in each template that needs them, or before you
  generate the fallbacks, which copy them.
- If you change the **Type** or the **Entity type** of the property, its fields no longer fit. In the **Properties**
  dialog of an existing type, Omnia warns you, and saving removes them.

### Make a value smaller and paler

By default, every value of a title looks the same: in “The Matrix (1999)”, the year stands out as much as the name of
the film. To tone it down, select the same sliders icon, then **Secondary** under **Display**. The value becomes smaller
and paler, with its prefix and suffix, and the example under the choice shows the result. In a subtitle, whose text is
already pale, it only becomes smaller. The name of the property also looks smaller and paler in its zone.
**Normal** brings back the usual look.

The choice applies only to that zone of that template: set it in each template that needs it, or before you generate the
fallbacks, which copy it. It shows on the cards and in the **Preview**. Where a title is plain text, like in a dialog’s
title or the activity log, nothing changes.

### Add fallback templates

- **Generate fallbacks**, on a template, adds after it copies of the template without one or more of its optional
  properties, from the most complete to the simplest. It skips the copies already in the list and the ones that
  would have no title. You can then change or delete them.
- **Add a template** adds a template. A template’s buttons duplicate it or delete it. A type holds up to 100
  templates: **Add a template** and **Generate fallbacks** stop there. A template you leave without any property is
  removed when you save or go to the next step.
- Drag a template by its grip to reorder the list: Omnia tries the templates from top to bottom.

A required property always has a value, so a template made only of required properties can always be used. When the
last template has an optional property, a warning says that some items may show “Untitled book”: generate its
fallbacks, or end the list with a template made only of required properties.

### Put the subtitle above the title

**Subtitle position** applies to the whole item type: **Below title**, the default, or **Above title**. With
**Above title**, each template shows its **Subtitle** zone first, in the order of the result.

### Check the header in the preview

Select **Preview**, at the right of **Templates**: it shows an item with example values, and which template it uses,
like “Using template 1”. To see which template takes over when a value is missing, check the property under
**Simulate empty**. Select **Close** to return to the templates: the properties you checked stay checked as long as
you stay on the header.

### When no property can be the title

If the type has only **Long text**, **Yes/No**, **Link**, **Gallery** and **Item** properties, the step has no template
and items show “Untitled book”. Add a **Text**, **Number**, **Date** or **Entity** property to the type to give its
items a title.

## Set up the card layout

On **My collection**, an item’s card shows its title and subtitle, from the [header](#set-up-the-header), then the
properties the card layout places under them. The **Layout** step and dialog have two parts:

- **Available properties**, first: the properties the card doesn’t show. A property left there still shows in the
  header if a template uses it.
- **Card**: a card with a strip standing for its header, then three areas, without names: two columns side by side
  at the top, and one area across the card below them, for long texts like a summary.

Each property is in exactly one place. Drag it by its grip from **Available properties** into an area, from one area to
another, or back; drag it within an area to reorder it. With the keyboard, move to its grip with Tab, press Space or
Enter to pick it up, move it with the arrow keys, then press Space or Enter to drop it, or Escape to cancel. **Available
properties** keeps the order of the type’s properties. A **Gallery** only goes in the area across the card.

For example, books with Publisher in the left column, Read in the right one and Summary across the card:

| Area | Properties | Dune shows |
| --- | --- | --- |
| Left column | Publisher | Publisher: Chilton Books |
| Right column | Read | Read: Yes |
| Across the card | Summary | Summary, its label above its paragraphs |
| Available properties | Title, Author, Year | Only in the header: Dune, Frank Herbert (1965) |

On the card:

- A property shows in its area only when it has a value: an empty property is hidden, and so is a **Yes/No** left on
  **Not set**. An area with nothing to show takes no space.
- A property in an area shows even when the header shows it too. To show a property only in the header, leave it in
  **Available properties**.
- On a narrow screen, like a phone, the columns stack: the left one, then the right one, then the area across the card.

A type whose properties are all available shows nothing under its items’ header until you place some.

### Choose what the card shows of an entity

By default, an **Entity** property on the card, like the publisher of a book, shows the title of each entity. As in the
[header](#choose-what-shows-of-an-entity), you can show other properties of it instead. For example, with the Name of a
publisher, then its City with the prefix `· `, Good Omens shows “Publisher: Gollancz · London”.

1. Drag the property into an area of the card. It then has a sliders icon, at its right (**Fields of Publisher** for
   Publisher).
2. Select this icon, then **Add a field**, and choose a property. The menu lists the **Text**, **Number** and **Date**
   properties of the entity type that aren’t there yet.
3. Fill in its **Prefix** and its **Suffix** if needed. The button with two letters A makes the field smaller and paler.
4. Drag the fields by their grip to order them. The example under the list shows the result.

- An entity shows only the fields it has a value for. With none, it shows its title.
- The value associated with an entity, like the role of an actor, comes after its fields, in parentheses: “Keanu Reeves
  · Canadian (Neo)”.
- The card and the header each have their own fields: changing one leaves the other as it is.
- The fields follow the property from one area to another. If you save while it is in **Available properties**, they are
  lost.

### Check the card in the preview

Select **Preview**, at the right of **Card**: it shows an item’s card with example values, the same as for the header,
like Dune by Frank Herbert, Chilton Books for a publisher, a two-paragraph summary and Yes. An **Entity** shows the
fields chosen for the card, and a **Gallery** grey tiles in place of its images. A property that associates a value with
each entity also shows an example of it, in parentheses. The grey rectangle at the left is where an item’s image goes.
Select **Close** to return to the layout.

### When the properties change

A property you add to the type goes to **Available properties**. A property you delete leaves the card. A property whose
type changes stays where it is, unless it was in a column and becomes a **Gallery**. A property you rename or reorder
stays too: the order of the properties only orders **Available properties**. An **Entity** property whose **Type** or
**Entity type** changes loses the fields chosen for it: the **Properties** dialog warns you before you save.

## Choose what the lists sort by

When someone sorts a list by **Title**, items follow the title that their header gives them, then their subtitle. The
title that reads best isn’t always the one that sorts best: to keep the volumes of a series together and in order,
choose a sort title. It only sorts: no card shows it.

1. On the type’s card, select **Configure**, then **Sort title**.
2. Under **Sort by**, select **Custom**. The first time, the list has the properties of the title and the subtitle of
   the header’s first template, each on its own line, except those that a sort title can’t have.
3. Select the **+** of a line to add a property to it, or **Add a line**. A property can be there only once, and a sort
   title holds up to 100 lines. The × of a property removes it from its line, and the bin deletes the whole line.
4. Drag the lines by their grip to reorder them, and the properties within a line or to another one. With the keyboard,
   move to the grip with Tab, press Space or Enter to pick it up, move it with the arrow keys, then press Space or Enter
   to drop it, or Escape to cancel.
5. Select **Save**. The lines without a property are removed, and the items that exist already move at once.

The first line sorts the items, and each of the next ones decides between those that are still equal. A line counts only
when all its properties have a value; otherwise, it’s skipped. For example, with **Series** and **Volume** on the first
line, **Title** on the second and **Year** on the third:

| Book | Sorts by |
| --- | --- |
| With a series and a volume | Series, volume, title, year |
| With a series but no volume, or with neither | Title, year |

To keep a book without a volume beside its series, put **Series** and **Volume** on two lines. When no line is complete,
the item follows its title, then its subtitle.

You can use the **Text**, **Number**, **Date** and **Yes/No** properties, even those that aren’t **Sortable**, and an
**Entity** without **Several values**. An entity counts by the sort title of its own type.

To go back to the usual order, select **Title, then subtitle**, then **Save**. If you delete a property of the sort
title, or change it so that it no longer fits, the **Properties** dialog warns you, and saving removes it from there.

## Change an item type

On the type’s card, **Edit** opens its definition: names, gender and slug. Renaming a type keeps its slug: change the
slug yourself if needed. A new slug changes the address of the type’s page: links to the old one stop working.

The card’s **Configure** menu opens the rest, each in its own dialog:

- **Properties**: add, edit, delete or reorder them, or change their [validation
  rules](#make-properties-depend-on-each-other), then select **Save**. Nothing changes until you save, except what
  you change in a property [shared with other item types](#change-it-for-every-type).
- **Header**: change it as described in [Set up the header](#set-up-the-header), then select **Save**.
- **Sort title**: change it as described in [Choose what the lists sort by](#choose-what-the-lists-sort-by).
- **Layout**: change it as described in [Set up the card layout](#set-up-the-card-layout), then select **Save**, which
  stays unavailable until you change something.

### Delete a property used in the header

When you delete a property that the header uses, or change its type to **Long text**, **Yes/No**, **Link**, **Gallery**
or **Item**, which can’t be in a title or a subtitle:

- If the property is the whole title of a template, Omnia refuses in a small dialog that names the templates. Select
  **OK**, add another property to their titles in **Header**, then try again.
- Otherwise, the dialog warns that saving also removes the property from the templates where it appears. Templates
  that become identical are merged into one.

Renaming a property, or changing its slug, doesn’t change the header.

### Delete or change a property that items use

While at least one item, in anyone’s collection, has a value for a property, Omnia refuses to delete the property,
unless it’s a **Gallery** (see the end of this section), or to change its type, since those values would be lost. A
small dialog says why, with the number of items, like “Author can’t be deleted” and “12 books have a value for it.” It
opens over the **Properties** dialog when you delete the property, and over the property’s dialog when you save a new
type. Select **OK** to close it: nothing changes. You can still rename the property, or change its slug: the items keep
their values.

The same goes for the **Entity type** of an **Entity** property. You can uncheck its **Several values** as long as no
item has more than one; otherwise, the dialog says how many do, like “3 books have several.” It’s the same for the
**Precision** of a **Date**: you can fix it as long as no item has a date with another one (see [Precision of a
date](property-kinds.md#precision-of-a-date)).

If someone gives an item a value for the property while your **Properties** dialog is open, saving is refused in the
same kind of dialog, titled “The properties can’t be saved”. Select **OK**, then **Cancel**, and open **Properties**
again: it counts the items anew.

You can change or remove the value that a property associates with each entity, like the role of each actor, even while
items use it. When you uncheck **Associate a value with each entity** or **Several values**, or change the value’s
**Value kind** or **Entity type**, the values already filled in no longer fit. When you save the properties, Omnia says
how many items have some: select **Save and delete** to delete these values, for every user, or **Cancel** to go back to
the properties. If that number has grown in the meantime, nothing is saved and Omnia asks again with the new one. The
entities stay on the items. Deleted values can’t be recovered. Changing the **Value label**, or its format, lengths,
limits and precision, deletes nothing.

You can delete a **Gallery** even while items have images in it. When you save the properties, Omnia says how many
images go: select **Save and delete** to delete them, for every user, or **Cancel** to go back to the properties.
Deleted images can’t be recovered. The **Type** of a **Gallery** can’t change as long as an item has an image in it.

### Change a property that links items

Once items are linked through an **Item** property, the rules above apply, and some of its other fields can’t change
either, since the links depend on them. A small dialog says why:

- **Two-way** can’t be checked nor unchecked.
- **Label the other way** can’t be added nor removed. You can change its text.
- **Item types** keeps the types of the items that others are linked to. You can add types at any time.
- A **Two-way** property can’t stop being shared.

To change one of these, users have to remove the links first. See [Links between
items](property-kinds.md#links-between-items) for what these fields do.

## Share a property between item types

When several types need the same property, like a year for books, records and films, define it once and share it. A
change of its label or its limits then applies to every type that uses it.

These are the same for every type: the label, the slug, the type, the entity type or the item types, **Two-way** and the
label the other way, **Several values**, the value of each entity, the format, lengths, limits and precision,
**Filterable**, the default filter, and **Sortable**. Each type keeps its own **Required**, the order of its properties,
its header, its sort title, its card and its [validation rules](#make-properties-depend-on-each-other).

### Create a shared property

1. On **Item types**, under the types, find **Shared properties**. Each one shows the item types that use it, or **Not
   used yet**.
2. Select **New shared property**, fill it in like any [property](property-kinds.md), then select **Add**.

### Use it in an item type

1. On the type’s card, select **Configure**, then **Properties**.
2. Select **Add a shared property**, then choose one. The menu lists only those the type doesn’t use yet.
3. Select **Save**. The property has a **Shared** badge. Place it in the **Header** or the **Layout** if you want it to
   show.

To make it **Required** in this type only, open it with its pencil, check **Required**, then select **Save** in this
dialog, and again in **Properties**.

If another property of the type has the same slug, Omnia refuses. Change the slug of one of them, then try again.

### Share a property that already exists

1. In **Properties**, open the property with its pencil.
2. Check **Share with other item types**, then select **Save** in this dialog, and again in **Properties**.

The items keep their values, and the header and the card don’t change. The property isn’t merged with those of other
types, even with the same label: a type that already has its own **Year** keeps it.

### Change it for every type

Open it from **Shared properties**, or from the properties of any type that uses it. A note names the item types that
change with it, like “Shared by Books, Records and Films.” When you select **Save**, the change applies at once to all
of them. Only **Required**, when you open it from a type, waits until you save the type’s properties.

The rules for [a property that items use](#delete-or-change-a-property-that-items-use) apply to the items of all these
types: when one of them prevents the change, Omnia names it. Omnia also refuses a new **Type** that can’t be in a title
when the property is the whole title of a template, and names the item types whose header has that template.

When a new **Type** or **Entity type** no longer fits the headers, the sort titles or the cards of some item types, or
when you check **Several values** for a property of a sort title, a note names them before you save. Saving then removes
the property from the headers and the sort titles where it no longer fits, or removes the fields they show of each
entity. The [validation rules](#make-properties-depend-on-each-other) belong to each type, like **Required**. The note
also names the types whose rules a new **Type** no longer fits: saving takes the property out of them, or deletes them.

### Remove it or delete it

- **From one type:** delete it in the type’s **Properties**, as you would any property. The other types keep it.
- **For good:** in **Shared properties**, select its delete button (the bin), then **Delete**. Omnia refuses while an
  item type uses it, and names the types.

### Stop sharing

1. Open the property, then select **Stop sharing**. The button is there once an item type uses the property.
   If you have just added it to a type, save the type’s properties first.
2. Select **Stop sharing** again to confirm.

Every type that used it keeps its own property, with the same settings and the values of its items. A change to one no
longer changes the others.

## Reorder the item types

Drag a card by its grip to move it. The new order is saved at once. The tabs of **My collection**, and the item types
under it in the menu of a phone or a tablet, follow it.

## Delete an item type

Select the card’s delete button (the bin), then **Delete**. Its properties are deleted too, and so are its items, in
every user’s collection: when the type has items, the confirmation says how many, like “Its properties and its 12 books
will be deleted too.” This can’t be undone.

The [links to these items](property-kinds.md#links-between-items) are removed from the items of other types, and the
confirmation says how many lose one. Omnia refuses to delete the type when a property of another type, or a shared one
that no type uses, links to its items alone, since it would link to nothing: add another type to its **Item types**, or
delete it first. A shared property that only this type uses, and that links to its items alone, is deleted with it.
