---
section: administration
order: 1
permission: manage item types
---

# Manage item types

Item types are managed from **Item types**, in the header. Each type shows as a card with its name and its number of
properties. To learn what types and properties are for, see [Item types, properties and items](concepts.md).

## Create an item type

1. Select **New item type**, or **Create an item type** when there is none yet.
2. Fill in the definition:
   - **Singular name** and **Plural name**, like `Figurine` and `Figurines`. Omnia suggests the plural; when English
     and French rules disagree, it offers both.
   - **Gender in French**, so French text agrees with the name, like « Nouvelle figurine ».
   - **Slug**, which follows the plural until you change it. It must be unique among item types.
3. Select **Properties →**. If the slug is already used, Omnia says so here.
4. Add at least one property: select **Add a property**, fill in its label, kind and whether it is required, then
   select **Add**. Drag the properties by their grip to order them.
5. Select **Create**.

## Change an item type

On the type's card:

- **Edit** opens its definition: names, gender and slug. Renaming a type keeps its slug: change the slug yourself if
  needed.
- **Properties** opens its properties: add, edit, delete or reorder them, then select **Save**. Nothing changes until
  you save.

## Reorder the item types

Drag a card by its grip to move it. The new order is saved at once.

## Delete an item type

Select the card's delete button (the bin), then **Delete**. Its properties are deleted too, and this can't be undone.

## Rules

- A slug is lowercase letters and digits, in words joined by single hyphens, like `comic-books`.
- A property's slug is unique within its type; two types may both have an `author` property.
- For the kinds of properties, see [Property kinds](property-kinds.md).
