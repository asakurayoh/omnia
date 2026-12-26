---
section: start
order: 1
permission: manage settings
---

# Getting started

In this tutorial, you set up a fresh Omnia, sign in as its administrator and create your first item type: books, with
a title, a number of pages and whether you have read them. It takes about ten minutes.

You need:

- an Omnia that is installed and running, but not set up yet (see [Install Omnia on a server](install.md));
- a way to sign in: email delivery (see [Set up email delivery](email.md)), Google sign-in set up from the server (see
  [Turn on Google sign-in](google.md#from-the-server)), or both;
- access to the server’s command line.

## 1. Get the setup token

Until it has an administrator, Omnia asks for a setup token, so that only someone with access to the server can claim
it. On the server, in Omnia’s folder, run:

```sh
sudo -u omnia ./omnia setup:token
```

It prints a token like `4Q7P-K2ZD-9XWM`. Keep it at hand.

## 2. Create the administrator

1. Open Omnia’s address in your browser. Every page leads to the setup page. If the **Diagnostics** page
   shows instead, see [Omnia isn’t ready yet](troubleshooting.md#omnia-isnt-ready-yet).
2. Pick the language of the application: **English** or **Français**. The page switches at once.
3. Enter the setup token, then select **Continue**. Case, spaces and dashes don’t matter.
4. Enter your name and your email address, then select **Finish setup**. This address is the one you will sign in
   with: with Google sign-in, enter the address of your Google account.

The page says **Setup complete**. Select **Sign in**.

## 3. Sign in

With email delivery, sign in with a code:

1. Your address is already filled in. Select **Email me a code**.
2. Open the email from Omnia and enter its six-character code.
3. Select **Sign in**.

With Google sign-in only, select **Continue with Google**, then pick the Google account of the address you entered in
step 2. If you gave a Google Workspace domain, it must be an account of that domain.

You land on **My collection**. The application’s header also has **Statistics** and, because you are the administrator,
**Item types**, **Entity types**, **Settings** and **Activity**. On a phone or a tablet, these links are under the menu
button, at the right of the header.

## 4. Create the Books item type

An item type is a kind of thing you collect. Create one for books:

1. In the application’s header (on a phone or a tablet, under its menu button, at the right), select **Item types**, then
   **Create an item type**.
2. In **Singular name**, type `Book`. Omnia suggests `Books` as the plural and `books` as the slug.
3. In **Gender in French**, keep **Masculine**: French text will say « Nouveau livre ».
4. Select **Properties →**.

## 5. Add its properties, header and card layout

Properties are the fields that describe a book. Add three:

1. Select **Add a property**. In **Label**, type `Title`; keep the **Text** type, turn on **Required**, then select
   **Add**.
2. Add `Pages`, of type **Number**.
3. Add `Read`, of type **Yes/No**.
4. Select **Header →**. Omnia suggests `Title` as the title of each book: keep it.
5. Select **Layout →**. Drag `Pages` by its grip from **Available properties** into the card’s left column, and `Read`
   into its right column, so that each book’s card shows them under its title.
6. Select **Create**.

A message confirms **Item type Books created.**, and the page shows a Books card with 3 properties.

## What’s next

You have an Omnia with its administrator and a first item type. From here:

- Let users sign in with Google, if they don’t yet: [Turn on Google sign-in](google.md).
- Add your first book under **My collection**: [Manage your collection](my-collection.md).
- Add other item types, or change Books, from **Item types** in the application’s header (on a phone or a tablet, under
  its menu button, at the right).
- Learn what each part of Omnia is for: [Item types, properties and items](concepts.md).
