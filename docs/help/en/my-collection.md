---
section: using
order: 5
---

# Manage your collection

Your collection is all your items: the books, records or anything else you collect, each described by the properties of
its item type. Open it from **My collection**, in the application’s header (on a phone or a tablet, under its menu
button, at the left); it’s also the page you land on when you sign in. Other users don’t see your collection and can’t
change it; administrators who read the activity log see what you add, edit and delete. To learn what item types and
properties are, see [Item types, properties and items](concepts.md).

## Before your first item

Every item belongs to an item type. When there is none yet, **My collection** says so. If you manage item types,
select **Create an item type**; otherwise, ask an administrator to create one.

## Add an item

1. Select **Add an item to my collection**. Once your collection has items, the button sits at the right of the
   page’s title.
2. If there are several item types, choose the type of the new item. With a single type, the form opens at once.
3. Fill in the form, titled after the type, like “New book”. It has one field per property of the type, in the type’s
   order. A field marked **Optional** may stay empty; the others need a value.
4. Select **Add**.

A message confirms it, like “Book **Dune** added.”, and the item shows at the top of your collection, on its
first page.

## Fill in the fields

Each field depends on the type of its property:

| Type of property | Field | What it accepts |
| --- | --- | --- |
| **Text** | A line | Up to 255 characters |
| **Long text** | A box for paragraphs | Any length. Line breaks are kept |
| **Number** | A number | A whole number, like `1965`: no decimals |
| **Yes/No** | **Not set**, **Yes** and **No** | Leave it on **Not set** when it doesn’t apply or you don’t know. When the property is required, only **Yes** and **No** are offered, and one must be chosen |

When a value is refused, the reason shows under its field.

## Read your collection

Items show newest first, one card each. A card shows:

- the item’s title, often with a subtitle, like “Dune” with “Frank Herbert (1965)” below it. The item type chooses
  which properties make them, and skips those that are empty; when it has nothing to show, the card says “Untitled
  book”;
- the name of its item type, like **Book**, next to the title;
- under them, the properties its item type places on the card, each with its label: two columns side by side, like
  “Publisher: Chilton Books” and “Read: Yes”, then longer values across the card, like a summary, the label above.
  Empty properties are hidden, a Yes/No left on **Not set** included. On a phone, the columns stack.

Which properties a card shows, and where, is the item type’s card layout, which administrators choose under **Item
types**. A type whose layout places nothing shows only the title and subtitle.

Your collection shows 30 items a page. When it has more, **Previous** and **Next**, under the last card, move between
pages. The page is in the address, so you can reload or bookmark it.

Sorting, filtering and searching your collection aren’t available.

## Edit an item

1. On the item’s card, select **Edit**. The form opens, filled in, titled after the item, like “Edit Dune”.
2. Change the values. **Save** becomes available once something has changed.
3. Select **Save**. You stay on the same page of your collection.

An item keeps its type: to make a book a record, add a new item and delete the old one.

## Delete an item

1. On the item’s card, select the delete button (the bin).
2. Select **Delete**.

The item is removed from your collection. This can’t be undone. You stay on the same page, or go to the last one if that
was its only item.

When an administrator deletes an item type, its items are deleted too, from every collection.
