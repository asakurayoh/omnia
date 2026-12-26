---
section: using
order: 5
---

# Manage your collection

Your collection is all your items: the books, records or anything else you collect, each described by the properties of
its item type. Open it from **My collection**, in the application’s header (on a phone or a tablet, under its menu
button, at the right); it’s also the page you land on when you sign in. Other users don’t see your collection and can’t
change it; administrators who read the activity log see what you add, edit and delete. To learn what item types and
properties are, see [Item types, properties and items](concepts.md).

## Before your first item

Every item belongs to an item type. When there is none yet, **My collection** says so. If you manage item types,
select **Create an item type**; otherwise, ask an administrator to create one.

## See the items of one type

Each item type has its own page, with only your items of that type. The number beside its name is how many you have.

- On a computer, open **My collection**, then select a tab under the header, like **Books**. When there are too many
  tabs for the width, scroll them sideways.
- On a phone or a tablet, select the menu button, at the right of the header, then the type under **My collection**.

**All**, or **My collection** in the menu of a phone or a tablet, goes back to every item. While you have none of a
type, its page says so, like “No books yet”, with the button to add one.

## See the items of an author or another entity

1. Open the list of the entity, like **Authors**, from the **Entities** menu (see [Open a list of
   entities](entities.md#open-a-list-of-entities)).
2. In the **Items** column, select the number on its row. **None** can’t be selected: none of your items uses that
   entity.
3. If [the page of the entity](entities.md#open-the-page-of-an-entity) opens, your items are under its properties. To
   sort them or to select several, select **View in My collection**.

**My collection** then shows only those items, of every type, with the entity under the title, like “Author: Frank
Herbert”. Select the × beside it to see your whole collection again.

From **All**, you can also select the name of the entity on a card (see [Follow an author or another
entity](#follow-an-author-or-another-entity)).

If you add or copy an item from there, you go back to your whole collection. When none of your items uses the entity
anymore, the page says “No matching item”: select **Show the whole collection**.

## Add an item

1. On the page of a type, select its button, like **Add a book**: its form opens at once. On **All**, select **Add an
   item**. Once there are items, the button sits at the right of the page’s title.
2. On **All**, if there are several item types, choose the type of the new item. With a single type, the form opens at
   once.
3. Fill in the form, titled after the type, like “New book”. It has one field per property of the type, in the type’s
   order. A field with a `*` after its label needs a value; the others may stay empty.
4. If you like, [add an image](#add-an-image), like the cover of a book.
5. Select **Add**.

A message confirms it, like “Book **Dune** added.”, and the list opens on the page that holds the item: the page of its
type, or **All** if you added it from there. The new item is at the top, unless you chose [another order](#sort-a-list).

### Add several in a row

To keep the form open for the next item, select the arrow beside **Add** instead, then:

- **Add and create another**: the item is added, and the form opens again, empty.
- **Add and copy**: the item is added, and the form opens again with the same values and the same image, like the
  [copy](#copy-an-item) of the item just added. The text of the first field is selected: type to replace it. It’s handy
  for the volumes of a series.

When you’re done, select **Add** for the last item, or **Cancel** if there is nothing more to add: the items already
added stay in your collection.

## Fill in the fields

Each field depends on the type of its property:

| Type of property | Field | What it accepts |
| --- | --- | --- |
| **Text** | A line | Up to 255 characters, or a number like an ISBN or a barcode when the property asks for one |
| **Long text** | A box for paragraphs | Any length. Line breaks are kept |
| **Number** | A number | A whole number, like `1965`: no decimals |
| **Date** | A button that opens the choice of the date | A year, a month or a day, or only the one that the property asks for (see [Choose a date](#choose-a-date)) |
| **Link** | **Address**, and **Text to show** | An `http` or `https` address of up to 2,048 characters, and an optional text of up to 255 (see [Add a web address](#add-a-web-address)) |
| **Gallery** | The images, then an **Add** box | Several images, up to the number beside the name of the property (see [Add several images](#add-several-images)) |
| **Entity** | A list to choose from, with a **+** button | One entity, or several when the property allows it (see [Choose an author, a publisher or another entity](#choose-an-author-a-publisher-or-another-entity)) |
| **Item** | A list to choose from | One of your other items, or several when the property allows it (see [Link an item to others](#link-an-item-to-others)) |
| **Yes/No** | **Not set**, **Yes** and **No** | Leave it on **Not set** when it doesn’t apply or you don’t know. When the property is required, only **Yes** and **No** are offered, and one must be chosen |

A property can also ask for a certain length, or for a number within limits, like a year between 1450 and 2100. An ISBN
or a barcode can be written with or without spaces and hyphens: Omnia shows it its own way.

### When fields depend on each other

Administrators can tie several properties together, like a book that needs a title or a series. The `*` then follows
what you fill in: **Title** and **Series** both have it while they are empty, and lose it once one of them has a value.
Another field can get it because of a choice you made, like a rating once **Read** is **Yes**.

When you save and something is missing or doesn’t match, the form goes to the first error:

- a message under a field, like “Required when Read is Yes.”, is about that field alone;
- a message in the red box at the top, like “Enter a value for Title or Series.”, is about several fields, which are red
  too. Changing one of them clears the message.

`0` and **No** count as a value. **Not set** doesn’t.

### Choose a date

You don’t need the whole date: a year is enough, or a month and its year.

1. Select the field, which shows the date chosen or says **Choose a date**, or **Choose a year** or **Choose a month**
   when the property asks for one.
2. Select **Year**, **Month** or **Day**, for what you know of the date. These buttons aren’t there when the property
   always asks for the same one.
3. For **Year**, select the year. For **Month** or **Day**, select the year at the top to choose another one, and for
   **Day**, the month beside it. The arrows go to the month, the year or the 12 years before and after.
4. For **Month**, then select the month. For **Day**, select the day.

You can also type the year, in the box above the years: any year from 1 to 9999, like 476. Then press Enter or, if your
phone’s keyboard has no such key, select the year under the box: the years shown follow what you type from the third
digit.

The date is chosen, and closed, once you select its last part. To empty the field, select the **×** at its right.

### Add a web address

A **Link** property has two fields, one beside the other, or one under the other on a phone:

- **Address**: the address of the page, like `https://example.com`. If you leave out `https://` before a
  domain, as in `example.com/page`, Omnia adds it. An address of another kind than `http` or `https`, such as `mailto:`,
  is refused, and so is one that contains a user name or a password.
- **Text to show**: what the card shows in place of the address, like “Publisher’s page”. Without it, the card shows the
  site’s domain, like “example.com”.

### Correct a value that is refused

When a value is refused, the reason shows under its field, or under its row in a list of entities. When it’s about
[several fields](#when-fields-depend-on-each-other), it’s at the top of the form. Correct the value, then save again.

An ISBN or a barcode is refused when it doesn’t have the right number of digits, or when its last digit doesn’t match
the others, which is often a typing mistake. If it’s really what is printed on your item, check **Save despite this
error**, under the message, then save: the card shows it as you wrote it. No other error can be ignored.

A value that was accepted before can be refused later, once an administrator changes the property. It stays on the item
until you save it again: you then have to correct it. An ISBN or a barcode can stay as it is, as **Save despite this
error** is already checked.

## Add an image

An item can have one image, like the cover of a book or a photo you took. It’s always optional. In the form, it sits at
the left of the fields, or above them on a phone.

1. Drop an image anywhere on the form, or select the dashed box to choose one. On a phone or a tablet, select **Choose
   an image**.
2. The image shows at once. Nothing is saved until you select **Add** or **Save**.

Omnia accepts JPEG, PNG, WebP and AVIF images, up to 10 MB and 64 million pixels, but not an animated AVIF. When a file
is refused, the reason shows under the image, and the image that was there stays. Some damaged files are refused only
when you select **Add** or **Save**: choose another one, or cancel.

To change an image, drop another one anywhere on the form, or select **Replace the image** (the two arrows). To take it
away, select **Remove the image** (the bin). **Cancel** leaves the item as it was.

When you replace or remove the image an item already had, you can get it back before saving: select **Restore the
previous image** (the curved arrow). It works even after several replacements, and the other fields keep what you typed.

Only you can see the images of your items. Omnia keeps the file as you sent it, with what it may hold, like the place
where a photo was taken, but shows only smaller copies without that information.

### Add several images

When an item type has a **Gallery** property, like **Photos**, its form has a place for several images, apart from the
item’s own. The number beside its name, like “5 of 10”, says how many it has and how many it can have.

1. Select **Add**, then choose one or several images. On a computer, you can also drop them on the gallery: dropped
   anywhere else on the form, an image becomes the item’s own.
2. Each image is sent as soon as you choose it, with a bar that shows its progress. **Add** and **Save** wait for the last
   one.
3. To change the order, drag an image to its place. On a touch screen, hold it first, then drag. With the keyboard, move
   to an image with Tab, press Space or Enter to pick it up, move it with the arrow keys, then press Space or Enter to
   drop it, or Escape to cancel.
4. To take an image away, select its ×.

Nothing changes on the item until you select **Add** or **Save**. When an image is refused, a message under the gallery
names it and says why, and the others are added. Images over the maximum are refused the same way. The images accepted
are the same as for [the item’s own](#add-an-image).

If you leave the form open for more than a day, the images you added may no longer be there when you save: remove those
that are marked in red, then add them again.

## Choose an author, a publisher or another entity

Some fields link the item to [entities](entities.md), like the authors of a book. Everyone shares them, so you choose
them from a list rather than type them. It works the same way in the form of an entity, like a publisher and its
country.

1. Select the field: its list opens, in the same order as a list sorted by **Title**, usually alphabetical. A detail in
   grey, like “American”, tells two people with the same name apart.
2. To search, type part of the name. Capitals and accents make no difference: “elisa” finds “Élisabeth Vonarburg”. A
   name with an ISBN is also found by its digits alone. The list shows 20 at most: when yours isn’t there, type more of
   its name.
3. Select the one you want.

In a field that takes only one, choosing another replaces it, and × clears it. In a field that takes several, the search
adds a row for each entity you choose, in the order in which you add them. To replace the entity of a row, select it and
choose another; to remove the row, select the × at its right.

With the keyboard, move through the list with the up and down arrow keys, press Enter to choose, and Escape to close the
list.

### Fill in the value of each entity

Some fields ask for something about each entity, like the role of each actor in a film. Fill it in beside the entity, or
under it on a phone. After you choose an entity, you can type its value at once.

For an actor with two roles, add the actor twice, with one role on each row. In these fields only, an entity can be
there several times. The card then shows it once, with all its values: “Keanu Reeves (Neo, Thomas Anderson)”.

### Add one that is missing

1. Select the **+** button, at the right of the field. If you typed a name in the search, it’s already filled in.
2. Fill in the form, then select **Add**. If the name already exists, Omnia asks before adding another.

The new entity is chosen in your item, and everyone can now use it. **Cancel** goes back to your item. Either way, the
item’s form keeps what you filled in.

The form of the new entity can have a **+** too, like that of a publisher for its country. The next form doesn’t: to add
what it needs, go through the **Entities** page first.

## Link an item to others

When the item type has a property for it, like **Sequel to**, you can link an item to others of your collection.

1. In the item’s form, select the field, then type part of the title of the other item. Only your own items show, those
   that the property accepts. When it accepts several types, each one says its own, like “Dune · Film”.
2. Select the item. When the property takes several, it goes on a row under the search, and you can choose another one.
   The × of a row removes it.
3. Select **Add** or **Save**.

There is no **+** button: add the other item to your collection first.

Some links show on both items. The form can then have two fields, one after the other, like **Sequel to** and **Prequel
to**: fill in the one that says what this item is. Linking “Dune Messiah” as the sequel to “Dune” also makes “Dune” the
prequel to “Dune Messiah”, and removing the link on one removes it on the other.

If the forms of both items are open at the same time, the last one you save decides whether they are linked.

## Read your collection

Items show one card each, starting with the last one added, unless you [sort the list](#sort-a-list) another way. To
browse your images instead, [show them as a grid](#show-your-items-as-a-grid). A card shows:

- the item’s image, whole, at the left, or a grey rectangle when it has none;
- the item’s title, often with a subtitle, like “Dune” with “Frank Herbert (1965)” below it. The item type chooses which
  properties make them, and skips those that are empty; when it has nothing to show, the card says “Untitled book”;
- the name of its item type, like **Book**, next to the title, on **All** only;
- under them, the properties its item type places on the card, each with its label: two columns side by side, like
  “Publisher: Chilton Books” and “Read: Yes”, then longer values across the card, like a summary, the label above. Empty
  properties are hidden, a Yes/No left on **Not set** included. On a phone, the columns stack;
- the images of a gallery, in a single row, at the end of which a number like **+6** counts those that don’t fit. Select
  it to show them all in place.

To see an image larger, [select it](#see-an-image-larger). To see an item on its own, [open its
page](#open-the-page-of-an-item).

An author or a publisher that is an entity shows by its current name: when someone renames it, your cards follow.
Several are separated by commas, like “Terry Pratchett, Neil Gaiman (1990)”. The card can also show other details of an
entity, like “Terry Pratchett · British”, which follow its changes too. A value filled in for an entity follows it in
parentheses, but not in the title nor the subtitle; that of a Yes/No shows as its label when it’s **Yes**, and not at
all otherwise.

A date shows in words, only as precisely as it was entered: “1965”, “August 1965” or “August 1, 1965”.

A web address shows as a link, with an icon that says it opens in a new tab. When it has its own text, on a computer,
point to it or reach it with Tab to see the domain it really leads to.

An ISBN shows with hyphens, like “978-2-07-036822-8”, or without any when the International ISBN Agency hasn’t assigned
it to a publisher. Copied from the properties of a card, it gives its digits only, ready to paste in a search; copied
from a title or a subtitle, it keeps its hyphens.

Which properties a card shows, and where, is the item type’s card layout, which administrators choose under **Item
types**. A type whose layout places nothing shows only the title and subtitle.

**All** and the page of each type show 30 items at a time. When there are more, **Previous** and **Next**, under the
last card, move between pages. The page is in the address, so you can reload or bookmark it.

To see your collection in numbers, like your most frequent authors, open its [statistics](statistics.md).

To find some of the items of a type, [filter its list](#filter-a-list). To find those of an author, whatever their type,
see [their items](#see-the-items-of-an-author-or-another-entity).

The titles of the items [linked to this one](#link-an-item-to-others) are links with a dotted underline: select one to
open its [page](#open-the-page-of-an-item).

### Show your items as a grid

Two joined icons switch between **List**, the cards, and **Grid**, the images with the title under each. They are at the
right of the page’s title on a computer, and at the right of the order on a phone or a tablet.

The grid has the same items, filters, order and pages as the list. An item without an image has a grey rectangle.
Select an item to [open its page](#open-the-page-of-an-item), where you can edit or delete it.

Omnia remembers your choice for each list, on all your devices. **All** and the page of each type can differ. The lists
of entities have no grid.

### See an image larger

Select the image of a card, or an image of a gallery: it opens over the page, with the title of the item or the entity
under it. It works on [the page of an item](#open-the-page-of-an-item) and on that of an entity too. In the grid,
selecting an image opens the page of the item instead.

- **To see another one,** use the arrows, the left and right arrow keys, or swipe on a touch screen. From a card, they go
  through the images of the items on the page of the list. From a gallery, they stay in it, and the number under the
  image says where you are, like “Photos · 2 of 10”. The image of the page of an item or of an entity is alone.
- **To close it,** press Escape, or select the × or anywhere outside the image.

### Follow an author or another entity

On the cards, a name with a dotted underline is a link, usually to the items that share it. Select it:

- **On the page of a type,** like **Books**, the list keeps only the items with that author, publisher or other entity.
  It replaces the filters you had. The name is a link when the page has a filter for its property.
- **On All,** the list keeps only the items, of every type, that use it. The name is a link when its property is shared
  between item types.
- **Anywhere else,** it opens [the page of the entity](entities.md#open-the-page-of-an-entity). The name is a link when
  the entity has a page.

In a list, the [order](#sort-a-list) stays. To see the whole list again, select **Clear all** or, on **All**, the ×
beside the name under the title.

## Open the page of an item

Each item has its own page, with its image in a larger size and the same properties as its card. A gallery shows all its
images there, larger too.

1. On the item’s card, select the open button (the two arrows), at the bottom right, before the clock. In [the
   grid](#show-your-items-as-a-grid), select the item itself.
2. To go back, select the name of the list above the image, like **‹ Books**. You find the list as you left it, with its
   filters, its order and its page.

At the bottom of the page, you can [edit the item](#edit-an-item), see [its history](#see-the-history-of-an-item) or
[delete it](#delete-an-item). Beside them is the day you added it and, if it’s another day, the day you last edited it.
To [copy the item](#copy-an-item), go back to its card.

You can bookmark the page: its address stays the same when the title changes. Opened from a bookmark, it goes back to
the list of its type. Only you can open the pages of your items.

## Sort a list

You can sort every list: **All**, the page of an item type, and the page of an entity type, like **Authors**.

- **On a computer,** use **Sort by**, at the right of the list: choose what to sort by, then the order beside it.
- **On a phone or a tablet,** select the order shown under the title, like **Date added, newest**, then another one,
  like **Title, A to Z**.

The list changes at once, and goes back to its first page.

| Sort by | Orders |
| --- | --- |
| **Date added** | **Newest** or **Oldest** first |
| **Title** | **A to Z** or **Z to A**. Items with the same title follow their subtitle. The administrators can choose another order for a type, like the series, then the volume |
| A **Text** or an **Entity** | **A to Z** or **Z to A**. An entity counts as in its own list sorted by **Title** |
| A **Number** | **0 to 9** or **9 to 0** |
| A **Date** | **Newest** or **Oldest** first |
| A **Yes/No** | **Yes** or **No** first |

**Date added** and **Title** are always there. The page of a type also has the properties that the administrators chose
to sort by, like **Year**. **All** doesn’t, since the types don’t have the same properties. Capital letters and accents
don’t matter, numbers inside a text are in order, like “Dune, Tome 9” then “Dune, Tome 11”, and what has no value always
comes last.

Omnia remembers your choice for each list, on all your devices. It’s yours alone: other users keep their own order. The
order is also in the address: whoever opens that address sees the list in that order, and keeps their own for the next
time.

## Filter a list

The page of an item type has a filter for each property that the administrators chose to filter by: usually every one
but the **Long text**, **Link** and **Gallery** ones. An **Item** property never has a filter. Without any filter, the
page has no **Filters**. **All** never has any, since the types don’t have the same properties.

1. Open [the page of a type](#see-the-items-of-one-type), like **Books**. On a computer, the filters are at the right of
   the list. On a phone or a tablet, select **Filters**, under the title: they open in a panel.
2. Fill in one filter or more. The list changes at once, and keeps the items that match them all:

   | Property | Filter |
   | --- | --- |
   | **Text**, **Long text** | A part of the text; capital letters and accents don’t matter |
   | **Number** | **Exactly** one number, or **Between** two. Choose which beside the property’s name. With **Between**, you can leave one side empty, like from 2000 |
   | **Date** | **Exactly** one date, or **Between** two. Choose which beside the property’s name. **Exactly** also finds the more precise dates in it: 1965 finds August 1965, but August 1965 doesn’t find a book that only says 1965. With **Between**, both dates are included, and you can leave one empty. An item then matches when any part of its date is in the period: a book from 1965 shows from March 1965 |
   | **Yes/No** | **All**, **Yes**, **No** or **Not set** |
   | **Entity** | The author, publisher or other entity to find: type a part of its name, then select it |
   | **Link**, **Gallery** | **All**, **Empty** or **Filled** |

3. In the panel, select the button that says how many items match, like **Show 3 books**, to go back to the list.

To remove a filter, empty it, or choose **All** for a **Yes/No**, a **Link** or a **Gallery**. On a phone or a tablet,
each active filter also has a label under the page’s title, like “Year: from 2000”: select its ×. **Clear all** removes
them all. When no item matches, the page says so, like “No matching books”, with the same button.

### Find the items left to complete

To find the items where a property has no value, like the books without a publisher:

1. In the filters, open the small list beside the property’s name. It shows how the filter works, like **Contains**,
   **Exactly**, **Between** or **Is**.
2. Select **Empty**. The field below turns grey and says **No value**. To find the items that have a value instead,
   select **Filled**: a number `0` counts as one.

To filter by a value again, choose another way in the same list, like **Contains**. To remove the filter, do the same,
or select **Clear all**. A **Yes/No**, a **Link** and a **Gallery** have no small list: choose **Not set**, **Empty** or
**Filled** in their field.

A **required** property can be empty too, on an item saved before the property was required.

### Save your filters as a view

A view keeps the filters you often use under a name, like “Unread”, on all your devices. Each list has its own views,
and nobody else sees yours.

To save one:

1. Fill in the filters.
2. Under **Filters**, select **⋯**, beside **View**, then **Save as a view…**.
3. Enter a name. The dialog shows the filters that the view keeps. Two views of a list can’t have the same name, even
   with other capital letters.
4. Select **Save**.

To use it, choose it under **View**: its filters replace those of the list. The [order](#sort-a-list) doesn’t change. As
soon as you change a filter, the list goes back to **Choose a view**, and keeps your other filters. The view itself stays
as you saved it: to keep the new filters, save them as another view.

To rename or delete a view, choose it, then select **⋯** and **Rename…** or **Delete the view**. Deleting a view asks you
to confirm, and doesn’t change what the list has.

If an administrator deletes a property or stops filtering by it, or if an entity is deleted, your views ignore that
filter and keep the others. If an administrator [merges](entities.md#merge-two-entities) an entity into another one,
your views filter by the one kept.

### Keep or share a filtered list

The filters are in the address: you can reload the page or bookmark it. Someone who opens the same address sees their
own items, not yours, and doesn’t get your [views](#save-your-filters-as-a-view). When you edit an item that then no
longer matches, it leaves the list. When you add or copy one, the filters are cleared, so that you see the new one. The
[order](#sort-a-list) stays.

## Edit an item

1. On the item’s card or on [its page](#open-the-page-of-an-item), select **Edit**. The form opens, filled in, titled
   after the item, like “Edit Dune”.
2. Change the values or the [image](#add-an-image). **Save** becomes available once something has changed.
3. Select **Save**. You stay on the same page.

An item keeps its type: to make a book a record, add a new item and delete the old one.

To give the same value to many items, [edit them at once](#edit-or-delete-several-items-at-once).

## Copy an item

To add an item that looks like one you have, like the next volume of a series, copy it rather than fill in everything
again.

1. On the item’s card, select **Copy**. The form of a new item opens, with “Copied from Dune.” under its title. The
   values, the image, those of the galleries and the links to other items are already filled in.
2. Change what differs. You can also replace or remove the [image](#add-an-image), then get the original’s back with
   **Restore the previous image**.
3. Select **Add**, or the arrow beside it to [add several in a row](#add-several-in-a-row).

Nothing is added before that: **Cancel** leaves your collection as it was. The original never changes, and the copy has
its own images: deleting one item leaves the other’s in place. When a link shows on both items, the linked items show
the copy too.

The values are checked like those of any new item. One that is no longer accepted has to be
[corrected](#correct-a-value-that-is-refused), and **Save despite this error** has to be checked again. If the original
lost its image or was deleted in the meantime, Omnia says so when you select **Add**: remove the image, or choose
another one.

## See the history of an item

To see what you changed in an item, and when, select the history button (the clock with an arrow) beside the bin, at
the bottom right of its card or at the bottom of [its page](#open-the-page-of-an-item).

The changes are grouped by day, newest first:

- **Edited** shows each value that changed: the old one struck through on red, the new one on green. In a text, only the
  words that changed are colored, unless almost all of it was rewritten.
- **Added** shows the values the item started with.
- An image shows as **Added**, **Replaced** or **Removed**, without the image itself.
- A gallery shows how many images it gained and lost, like “2 images added, 1 removed”. A new order alone isn’t in the
  history.
- A link to another item shows by the title of that item. When it shows on both items, it’s in the history of both, even
  if you changed it on one only. Deleting an item also shows in the history of each item that loses its link to it.
- **Through Claude**, under a change, means that you made it with that [AI assistant](assistants.md).

When there are many changes, select **Show more**, at the bottom, for the older ones. The history can’t bring back an
old value: to use it again, [edit the item](#edit-an-item).

Only you can open the history of your items. It lasts as long as the item. “No changes recorded yet.” means that Omnia
has none for this item. The oldest changes can be missing, when the activity log no longer has them. A change that
an administrator makes to the item type doesn’t show in it.

## Delete an item

1. On the item’s card or on [its page](#open-the-page-of-an-item), select the delete button (the bin).
2. Select **Delete**.

The item is removed from your collection, with its images. This can’t be undone. The items [linked to
it](#link-an-item-to-others) lose their link, even a required one: the confirmation says how many. You stay on the same
page, or go to the last one of the list if that was its only item. From the item’s page, you go back to the list.

When an administrator deletes an item type, its items are deleted too, from every collection.

To delete many items, [select them](#edit-or-delete-several-items-at-once) first.

## Edit or delete several items at once

First select the items, up to 500:

1. On **All** or on the page of a type, select **Select**, beside the button that adds an item.
2. On the card of each item, select **+ Select**, which becomes **✓ Selected**. Select it again to remove the item.
   In [the grid](#show-your-items-as-a-grid), selecting anywhere on the item does the same.
   Meanwhile, the cards have no open, history or delete button.
3. To add every item that matches the [filters](#filter-a-list), on every page, select **Select all**. When they are all
   selected already, it removes them instead.

The items selected are listed by name at the right of the cards. On a phone or a tablet, a bar at the bottom counts
them: select the count to see their names and **Select all**. The × beside a name removes that item.

You can change the page, the filters or the order: the selection stays. **All** and each type have their own, which is
still there when you come back or reload the page. It ends once you delete the items selected, select **Done**, sign
out or close the tab.

### Edit a property of the items selected

1. Select **Edit a property**.
2. Choose the **Property**. A **Gallery** or an **Item** isn’t in the list: change the images and the links of each item
   in its own form.
3. Choose the **Action**:
   - **Add**, for a property that takes several entities, like the authors of a book: adds the ones you choose after
     those that each item has. An item that already has them doesn’t change. When the property [associates a value with
     each entity](#fill-in-the-value-of-each-entity), it must have them with the same values.
   - **Replace**: gives your value to every item, in place of its own.
   - **Empty**: removes the value from every item. A required property can’t be emptied.
4. Unless you empty it, fill in the value.
5. Select the button that says how many items are selected, like **Edit 3 books**.

On **All**, you can only edit the shared properties that the types of all the items selected use. When there are none,
**Edit a property** can’t be selected: remove the items of some types, or work from the page of one type. If one of the
types requires the property, it can’t be emptied.

The items stay selected, so you can edit another property.

### Delete the items selected

1. Select **Delete**. Omnia names the items that go.
2. Select the button that says how many, like **Delete 3 books**.

The items are removed from your collection, with their images, and the selection ends. This can’t be undone. The other
items [linked to them](#link-an-item-to-others) lose their link: Omnia says how many before you confirm.

### When nothing changes

Either every item changes or none does. When a value is refused, correct it as in [the form of an
item](#correct-a-value-that-is-refused). When one of the items, once changed, has [fields that don’t go
together](#when-fields-depend-on-each-other), even since before, a message names the rule: edit that item in its own
form, or remove it from the selection. When one of the items no longer exists, it leaves the selection: try again with
the others.
