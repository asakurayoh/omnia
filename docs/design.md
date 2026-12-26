# Interface design rules

The rules every page and dialog follows, so that the whole interface looks and behaves the same. Build with the
components in `resources/js/components/ui/` (shadcn on UI SDK) and the theme in `resources/css/app.css`. When a new
rule is decided, add it here.

## Phones

The [table cells](#tables) and the [help's inline code](#reading-pages) switch to their phone layout below Tailwind's
`md` breakpoint (768 px), so from a tablet up they stay as on a computer. The [application's header](#the-header)
switches at `lg` (1024 px), and dialog buttons at `sm` (640 px), as their own rules say.

- **No page scrolls sideways from 360 px wide,** in English or in French, whatever the user's permissions. Content
  wider than the screen scrolls inside its own box, like a table, whose `Table` holds its own scroll container.
- **A sheet's close button is translated:** pass `closeLabel` to `SheetContent`, like `nav.close_menu`, since its
  default is the English “Close”.

## The logo

The logo is an oval O that leans to the right, thicker on its left, with a gray shadow inside its hole, white on black.

- *Omnia* means “everything” in Latin: the logo is its first letter, a closed line around all it holds. The hole is the
  room left for the collection, and for the next find.
- The shadow gives the letter a thickness: it becomes an object, like the ones on a shelf. It leans forward, and its
  uneven stroke recalls printed letters.
- Black and white leave the color to the covers, like the rest of the interface.

It has three versions:

| Version | Where |
| --- | --- |
| The icon, on its black square | The installed application: `resources/logo/icon.svg`, from which the PNG files of `public/` are made |
| Flat, the icon without its shadow, which is lost at that size, and with a larger O | The browser tab: `public/favicon.svg`, and `public/favicon.ico` made from it, for browsers that don't take an SVG |
| Bare, without the square, in the color of the text, the shadow at 45% opacity | The pages: `Logo`, in `resources/js/components/logo.tsx` |

- **In a header, the logo is the O of “Omnia”** (`Wordmark`): 32 px high, 12 px from the top and from the bottom, it
  almost touches the “mnia” that follows, in 16 px. The links share the baseline of “mnia”, so they sit a little below
  the center; the menu button stays centered, and [the avatar](#the-header) comes near the links. Screen readers get the
  whole name, not the drawing.
- **On a page without a header, the logo is alone above the title,** 60 px high: signing in, the code, setup's steps
  (`logo` of `AuthCard`) and the page [without a connection](deployment.md#without-a-connection).
- **The shadow goes under the O,** drawn first and reaching 6 units past the edge of the hole: if their edges only
  touched, the background would show between them as a thin line.
- **On the pages, a faint outline softens the edge of the O,** which looks like steps on an ordinary screen: 1.1 px wide
  at every size of the logo, at 30% opacity. A CSS blur doesn't do it: Chromium ignores one below about 1 px, and at
  1 px the logo looks out of focus.
- **When the drawing changes,** change it in `icon.svg`, `favicon.svg`, `logo.tsx` and `resources/views/offline.html`,
  and make the other files of `public/` again: `icon-192.png` and `icon-512.png` with corners rounded by 22%,
  `icon-maskable-512.png` and `apple-touch-icon.png` (180 px) with a full square, since the device cuts them itself, and
  `favicon.ico`, in 16, 20, 24, 32, 40 and 48 px, each drawn from the SVG at its own size. In the installed
  application's icons, the O stays within the central circle of 80% that Android never cuts.
- **The bar of the installed application,** or of a phone's browser, takes the background of the theme shown: the
  `theme-color` tag of `resources/views/app.html` holds both colors, for its script and for `applyTheme`.

## The header

The application's header (`AppLayout`, in `resources/js/layouts/app-layout.tsx`) holds the name, always whole, whose O
is [the logo](#the-logo), the links and the avatar, which opens the account menu.

- **It stays in place from page to page.** `AppLayout` is a persistent Inertia layout: one header stays mounted, so its
  menu finishes closing over the next page, however fast that page arrives. A new page takes it with its `layout`, and
  returns only its content, never an `<AppLayout>` of its own, which would build the header again on each visit. Use
  `appLayout`, not `AppLayout` alone: it also holds [the layout around every page](dev-toolbar.md#where-it-lives), with
  the toasts and the theme.

  ```tsx
  import { appLayout } from '@/layouts/page-layouts';

  export default function Loans({ loans }: Props) {
      const t = useTranslation();

      return (
          <>
              <Head title={t('loans.title')} />
              …
          </>
      );
  }

  Loans.layout = appLayout;
  ```

  Going to another page still starts that page afresh, but what `AppLayout` holds stays. A menu added to it takes its
  open state from `useMenuOpen` (`resources/js/hooks/use-menu-open.ts`), which closes it once another page shows, with
  the browser's **Back** button too. A visit that keeps the page's state, like a filter or the theme, leaves it open.
- **Below `lg` (1024 px), the links fold into a menu:** in French, with every permission, a narrower header would
  squeeze the name. The name then stays at the left, aligned with the content of the page, and a menu button comes just
  before the avatar, at the right. From `lg` up, the links sit between the name and the avatar, and the menu button is
  gone. Both take their links from `mainLinks` (`resources/js/lib/navigation.ts`): add a new link there, with the
  permission that shows it, and never to one of them alone.
- **Below `lg`, the menu and the account open in the same panel** (`HeaderPanel`): a `Sheet` from the right, with a
  header as high as the application's, its title and its close button centered in it. The first is titled **Menu**, the
  second with the user's name, with their email address under it. Their rows (`PanelLink`) are 40 px high without a gap,
  a separator stands between their groups, a long name wraps, and too many rows scroll under the header. From `lg` up,
  the avatar opens a `DropdownMenu` instead. A panel or a menu left open when the window passes `lg` disappears at once,
  without an animation, and stays closed when the window comes back.
- **The account's entries are written once** (`useAccountPages` and `logOut`), for the panel and the dropdown menu: add a
  new one there. Only the **Theme** row differs: a `SegmentedControl` in the panel, and in the menu [the row of
  icons](#menus) that its arrow keys can reach. Choosing a theme leaves either open.
- **The avatar shows a user icon, or the [picture the user chose](profile.md#the-picture)** (`UserAvatar`), never
  initials. The icon also shows while a picture loads and when it can't. Whatever it shows, its button is named
  **Account** for screen readers.
- **The avatar is a squircle with a thin border,** 32 px wide (the `squircle` utility, in `resources/css/app.css`). A
  browser that can't draw the shape gives it round corners. From `lg` up, it sits 4 px below the center of the header,
  near the links, which share the low baseline of the name. Below `lg`, there are no links and it stays in the center.
- **What administrators define gets one link, to a page that lists it,** not one link each nor a dropdown, since their
  number has no limit: **Entities** leads to a card per entity type, with its number of entities (see [the list of the
  types](entities.md#the-list-of-the-types)). With nothing to list, the link doesn't show.
- **The item types are the exception: they are tabs,** so that the pages of a collection stay in view. On those pages,
  from `lg` up, a row under the header (`CollectionTabs`) has **All**, then each item type, with the number of items in
  muted text; the current tab is underlined. They are links in a labelled `nav`, not `role="tab"`, since each leads to a
  page. With many types, the row scrolls sideways within itself, never the page, and opens on the current tab. Below
  `lg`, there are no tabs: in the phone's menu, **My collection** is itself the link to every item, with their number,
  instead of **All**, and the item types are indented under it with theirs. Both take their links from
  `collectionLinks`.
- **Statistics has the same tabs,** from `statisticsLinks`, since it has a page for each type too. Below `lg`, a select
  at the right of the page's title takes their place, not a second group in the phone's menu, which would double its
  length.
- **In the phone's menu, one separator** follows the item types, before the other links.
- **The current page is marked** with `aria-current="page"` (`isCurrentPage`, which ignores the query string). **My
  collection** is also marked on the page of an item type (`isCollectionPage`), **Statistics** on that of an item type's
  statistics, and **Entities** on that of an entity type or of an entity. The page of an item marks **My collection** and
  its type (`collectionPlace`). A tab of the statistics is marked on its own page only (`isTab`): **All** isn't on the
  page of a type. In the phone's menu, the current page's link is in bold on a muted background. Choosing a link closes
  the menu, even the current page's.

## Fields

- **Help text goes in a popover.** Put a `FieldHelp` (`resources/js/components/field-help.tsx`) beside the label: a (?)
  icon that opens on hover, tap or keyboard. Do not put help under the field.

  ```tsx
  <div className="flex items-center gap-1.5">
      <FieldLabel htmlFor="slug">{t('types.slug')}</FieldLabel>
      <FieldHelp label={t('common.help')}>{t('item_types.slug_description')}</FieldHelp>
  </div>
  ```

  Three exceptions stay visible, as a `FieldDescription`: the description of a settings row, which says what the whole
  setting does; the description of a form section (`FieldSet`/`FieldLegend`); and setup instructions the user must
  follow to fill the field, like where to find the Google client secret.
- **A required field has a muted gray `*` after its label,** and a field that may stay empty has only its label. Never
  write “Optional”, a `*` by hand or a legend. Set `required` on the `FieldLabel`, which shows the mark, and
  `aria-required` on the control, unless it has the browser's own `required`: the mark is hidden from screen readers and
  isn't a stop for the keyboard.

  ```tsx
  <FieldLabel htmlFor="singular" required>
      {t('types.singular')}
  </FieldLabel>
  <Input id="singular" aria-required … />
  ```

  - Hovering or tapping the `*` shows **Required** in the bubble of `FieldHelp`. A label that isn't a `FieldLabel`, like
    a column header, uses `RequiredMark` (`resources/js/components/required-mark.tsx`) alone.
  - The rule has no exception for a form whose fields are all required, like sign-in. A choice that always has a value,
    like a kind, has no mark, nor does a filter.
  - The mark follows the form: in the Google sign-in dialog, **Client ID** and **Client secret** get it once any field is
    filled, except a secret already saved. In the form of an item or an entity, it follows the [validation
    rules](items.md#rules-between-properties) of the type.
  - Two fields under one label, like a web address, share its mark: neither small label repeats it.
  - A `DateField` is a plain button, which can't have `aria-required`: with `required`, a hidden description says it.
- **A link button inside a sentence or a description is always underlined,** not only on hover, so it doesn't read as
  plain text: `<Button variant="link" className="h-auto p-0 underline">`, like **How do I get these credentials?** in
  the Google sign-in dialog. Inside a form, give it `type="button"` so it doesn't submit the form.
- **Errors** show under their field (`FieldError`, with `data-invalid` on the `Field` and `aria-invalid` on the
  control).
- **An error about several fields shows at the top of the form,** before anything else in its body, since it belongs to
  none of them, like “Enter a value for Title or Series.” in the item form (`RuleErrors`, in
  `resources/js/components/items/rule-errors.tsx`). It's a red `Alert` with an icon, which screen readers announce, with
  one line per error. The fields are red without a message under them: their `aria-describedby` points at that line. It
  clears once any of them changes. An error that one field alone can fix stays under that field, even when another one
  causes it.
- **After a refused save, the first error comes into view** when it's out of it, whether the page or the server refused:
  the box at the top, or else the first field with an error. `useFirstError` (`resources/js/hooks/use-first-error.ts`)
  does it in the forms of items and entities, which can be long enough to scroll.
- **Changing a field clears its error at once,** its message and its red state; the other fields keep theirs until
  they change too, or until the next submit. An error keyed under a field, like `values.<id>` or
  `header.templates.<i>.title`, clears with it; an error about a whole list, like `properties`, clears when the list
  changes. Before sending, a form runs all the checks it can at once, so that their errors show together, like a
  missing title and a year that isn't a whole number in the item form. How forms get it:
  - `useForm` from `@/hooks/use-form`, never Inertia's own, clears the errors of the fields whose value changed, and so
    does `useJsonForm`, for a form sent without leaving the page, like the one that adds an entity from an item's form;
  - `Form` from `@/components/form`, never Inertia's own, clears the error keyed by the `name` of the input that
    changed;
  - a form kept in local state, like the property dialog, and the page's own errors, like the setup token's, call
    `useClearChangedErrors` over their values;
  - a list that shows the errors of its entries as its own, like the property list or the card layout, clears them all
    when it changes (`clearErrorsUnder`, in `resources/js/lib/field-errors.ts`).
- **What was added and left empty goes away when saving, without an error,** like a line of a [sort
  title](item-types.md#the-sort-title-dialog) or a template of a header without any property. The page removes it before
  its checks, and the server does too, so that the errors that remain point at the right entry. Something filled in is
  never removed: it shows its error.
- **A choice among records that every user adds, or of several values, is a `Combobox`**
  (`resources/js/components/ui/combobox.tsx`, shadcn's adapted to `@ui-sdk/react`), like the entities of an item. A
  dropdown of anything else, like kinds, the types that administrators define or a filter by one of them, stays a
  `Select`. Don't run `shadcn add combobox`: it adds other libraries and overwrites `button.tsx`, `input.tsx` and
  `textarea.tsx`. Its rules:
  - several values show as rows under the search that adds them, in the order they were added, each with its × button. A
    row's choice can change in place. A single value has a button to clear it;
  - what a row associates with its choice, like an actor's role, is a second field, in a column with a small muted
    header. On a phone, it goes under the first with its label above it, and a line separates the rows. The label is
    never a placeholder, and the field's accessible name says both, like “Role of Keanu Reeves”;
  - several types that administrators defined, like the **Item types** of a property, show as chips in the field itself,
    each with its × (`ComboboxChipList`): they are few and have nothing else to fill in. A first choice for all of them,
    like **All item types**, replaces the others;
  - typing always searches, however few choices there are: a field that looks searchable never ignores what is typed;
  - it says when it is loading, when nothing matches and when the list can't be loaded;
  - what tells two choices apart, like a nationality, or the type of an item, follows the name in muted text;
  - a button that adds a missing choice is a **+** at its right, with an accessible name that says what it adds, like
    “Add an author”. What it adds is then chosen. In a list, the focus goes on to what the new row still needs. The form
    that the button opens has it too, but the next one doesn't, so that forms never pile up beyond three.
- **A date is a `DateField`** (`resources/js/components/dates/date-field.tsx`), never the browser's own date field,
  which asks for a whole day: a button that shows the date in words, like **August 1965**, or **Choose a date**, **a
  year** or **a month** by the precision of its property. Its popover opens over the page and pushes nothing, and closes
  once the last part of the date is chosen. No list opens over that popover: the month and the year above the days are
  buttons, which show the 12 months or 12 years in their place. An **×** in the field empties it, like the one of an
  entity, only when there is a date. On a touch screen, opening the popover focuses none of its fields, which would open
  the keyboard over it. The dates of the activity log's filter, which are always whole days, stay native fields.
- **A choice whose options need a description is a list of radio buttons,** one under the other (`RadioGroup`, in
  `resources/js/components/ui/radio-group.tsx`), not a `SegmentedControl`, like the picture on the profile. Each has its
  name in medium weight and its description in muted text under it. The radio button lines up with the name, at the top,
  however long the description is, and selecting either text chooses it. What an option needs, like a file, goes under
  its description and shows only while the option is selected.
- **Slugs and identifiers** use the monospace font (`font-mono`).
- **Controls keep their own width.** A vertical `Field` stretches its children to full width; wrap a control that
  should not stretch, like a segmented control, in a `<div>`.
- **An address to copy into another service** is a read-only field in a monospaced font with a **Copy** button at its right
  and a toast (`CopyField`, in `resources/js/components/copy-field.tsx`).
- **A form with many fields puts each label at the left of its field,** like the form of an entity, whose fields come
  from the properties of its type. Fields stay one per row, never side by side, except the two ends of a range, like
  **Minimum** and **Maximum** in the property dialog, which share a row in any form, and the two parts of a web address,
  **Address** and **Text to show**, which share one when their own container is wide enough (`AddressField`), each with
  a small muted label. The switch follows the width of the `FieldGroup`, not of the screen, so a dialog on a phone keeps
  its labels above its fields: from `@md/field-group` (28rem), the `Field` gets
  `@md/field-group:grid @md/field-group:grid-cols-[10rem_minmax(0,1fr)] @md/field-group:gap-x-4 @md/field-group:gap-y-2`,
  its `FieldLabel` `@md/field-group:pt-2` to line up with the control's text, and its `FieldError`
  `@md/field-group:col-start-2` to sit under the control. A form with an [image](#images), like the item form or that of
  an entity whose type allows one, is the exception: its labels stay above its fields, since the image takes the width
  at the left.

## Images

- **The image of a form** is an `ImageField` (`resources/js/components/image-field.tsx`): in a column of 128 px at the
  left of the fields from a tablet up, above them on a phone. It never has a visible label nor shows the file's name;
  its group and its icon buttons have accessible names, and the buttons a tooltip.
  - Without an image, a dashed box takes one, dropped or chosen, and says what is accepted. From a tablet up, it is in
    the 5:7 format, like a missing image, and grows if its text needs more height; on a phone, it is wide and low. On a
    device with a coarse pointer, whatever its width, it only offers to choose.
  - The whole dialog takes a dropped file: its title, its fields, its margins and its buttons. Dragging a file over any
    part of it says “Drop the image” in the box or over the image, and nothing else in the dialog changes. After the
    drop, the image scrolls into view. A file dropped outside the dialog does nothing, nor does an image dragged from
    the page itself.
  - The chosen image shows at once, whole, before it is saved, with **Replace the image** and **Remove the image** under
    it, or at its right on a phone. Removing asks nothing: only saving the form makes it final.
  - Once the form replaces or removes the saved image, **Restore the previous image** brings that one back, whatever
    was chosen since, leaves the other fields as they are, and moves the focus to **Replace the image**. The button
    comes last: at the right end of the row under the image or the box, or, on a phone, right after the bin or at the
    right of the box, which narrows. It never shows for a record without a saved image. In the form of a copy, the
    original's image counts as the saved one.
  - A refused file shows its error under the image, which stays as it was.
  - The form can't be sent while an image is being read, or it would be saved without it: **Add** or **Save** is
    disabled, and Enter in a field doesn't send the form either. The button works again, under the usual rules, once the
    image or its error shows, or as soon as the image is removed or restored. With several files chosen in a row, it
    waits for the last one. **Add anyway** and **Save anyway**, in the question about a duplicate, wait too.
- **The picture of a user** is the exception to an image always being whole: a [squircle](#the-header) shows only the
  visible area that the user chose, and a Gravatar is cropped around its center. Neither is ever stretched. The form
  shows the image whole, 192 px wide, darker outside a frame of the same shape that the user moves, and resizes by its
  corners (`ImageField` with `area`), and says so in a muted sentence under it. Without an image, the dashed box is a
  square of the same width, on a phone too. Only the box, or the image in its place, takes a dropped file: a file
  dropped elsewhere on the page does nothing. **Restore the previous image** is at the right, under the square or the
  image, on a phone too. The preview can't be dragged.
- **The image of a card** is at its left, everything else at its right, on a phone too: 128 px wide, 88 px on a narrow
  card. An image always shows whole, never cropped, 192 px high at most. Its `alt` is empty, since the title beside it
  says what it is. Without one, a missing image keeps the texts of all the cards aligned.
- **The image of a [page of one record](#the-page-of-one-record)** also shows whole, or as a missing image, with an
  empty `alt`. It's 260 px wide and 480 px high at most (`large`, on `ItemImage`).
- **An image opens larger** on a click, over the page, darkened (`resources/js/components/larger-image.tsx`): that of a
  card, that of the page of a record, and those of a gallery. A tile of [the grid](#the-grid-of-images) is a link
  instead, and a missing image or an example has nothing to open.
  - The image is a button with a zoom cursor, named after what it shows, like “Enlarge the image: Dune” or “Enlarge
    image 2 of 10”. The larger image is a dialog, titled after its item or entity. The focus goes back to that button.
  - It's whole, as large as the window allows, but no wider than its original on a computer, or than 384 px for a
    smaller one. On a phone, it takes the full width. Its title is under it, then **Photos · 2 of 10** for a gallery.
  - Round **Previous** and **Next** arrows go through the images of the cards of the list, or of the gallery. They are
    at both sides of the window from `md` up, and below at both sides of the title. The arrow is gone at each end, and
    an image that is alone has none. The arrow keys and a swipe do the same.
  - Escape, the cross at the top right and a click outside the image close it.
- **The images of a gallery** always show whole too: all have the same height, and their width follows
  (`resources/js/components/gallery.tsx`).
  - On a card, they are 52 px high, 44 on a narrow one, in a single row of at most four, fewer when they don't fit. A
    grey tile like **+6** counts the others: it shows them in place, on several rows, and the focus goes to the first
    one.
  - On the page of a record, all of them show, 96 px high, 88 on a phone.
  - None has a caption. Their `alt` gives their position, like “Image 2 of 10”.
- **The field of a gallery** is a `GalleryField` (`resources/js/components/items/gallery-field.tsx`):
  - After its label, muted text says how many images there are, like “5 of 10”. A dashed **Add** tile follows the last
    one, and goes at the maximum. It takes several files at once.
  - Files dropped on the field go to the gallery, and dropped anywhere else on the dialog, to the main image. Only the
    one that would take them shows it.
  - An image on its way is paler, with a progress bar at its bottom. As for the main image, the form can't be sent
    meanwhile.
  - The image itself is dragged, without a grip: at once with a mouse, after a long press on a touch screen, so that a
    swipe still scrolls. A muted line under the images says so, by the kind of pointer.
  - The cross at the top right of an image removes it without asking.
  - The files refused are listed under the field, each by its name with the reason, and the others are added. An image
    that the server no longer has gets a red outline.
- **A missing image** is a grey rectangle with an icon, in the 5:7 format, taller than wide like most covers
  (`MissingImage`, in `resources/js/components/missing-image.tsx`). It fills the width it is given, and the size of its
  icon can change (`iconClassName`). Use it wherever a page keeps the place of an image that is missing, never a copy of
  its classes; a form shows its dashed box instead.

## Cards and headings

- **`CardHeading` names an item or an entity** (`resources/js/components/card-heading.tsx`): the title in semibold on a
  card and, smaller, on a tile of [the grid](#the-grid-of-images), in medium weight in a [table's row](#tables), and the
  subtitle in small muted text. `place` says where it is: on the [page of the record](#the-page-of-one-record), it's the
  `h1`, in the size of any page's title.
- **A secondary value is smaller and paler than the text around it:** 85% of its size, normal weight, muted
  (`secondaryText`, in `resources/js/components/header-text.tsx`). In a subtitle, which is muted already, it only gets
  smaller: `text-muted-foreground` is close to the 4.5:1 contrast that text needs on the light background, so a paler
  tone or an opacity would go under it. Never put secondary text on a muted background, where it would too.
- **Labels sit at the left of their values,** in columns, except the wide area of an item, whose labels go above, like
  that of a long text or a gallery of an entity. When the left and right columns stack, their values still start at the
  same place (`ItemProperties`).

## The page of one record

`RecordPage` (`resources/js/components/record-page.tsx`) lays out the page of one thing, like an item or an entity:

- **A link back** comes first, not a breadcrumb: a left chevron and the name of the list, in small muted text, like
  **‹ Books** (`BackLink`). It leads to the list as the user left it. The title of the page isn't repeated beside it.
- **The image is at the left,** and the rest at its right: the title and subtitle, then the properties under a line. On
  a phone, everything stacks, the image first. For something that can't have an image, the rest takes the full width.
- **The actions are at the bottom left,** under a line: **Edit**, an outline button, then the others as muted icons.
  Editing stays on the page.
- **The dates are at the bottom right,** in small muted text, short and without the time: **Added on Mar 12, 2026**,
  then **Edited on Dec 23, 2026** when it's another day.
- **What uses the record comes last,** under the rest, across the page, with nothing at all when there is none. A link
  to the list that can sort, filter or select it is at the right of its title or tabs, under them on a phone.
- **Tabs inside the page,** like those of [what uses an entity](entities.md#what-uses-it), are links like the [tabs of
  the collection](#the-header) (`TabLink`, in `resources/js/components/tab-link.tsx`), closer to their text. The open
  one is in the address, and they keep the scroll position. With a single one to show, its name and its number are an
  `h2` instead.

## Links to entities

The name of an entity that is a link, to its page or to what uses it, and the title of a [linked
item](items.md#links-to-other-items), which leads to its page, are an `EntityLink`
(`resources/js/components/entities/entity-link.tsx`), on every page.

- **It's discreet,** since a card has many: a thin, dotted, pale grey underline, solid and dark grey on hover and on
  keyboard focus. The text keeps its color.
- **It covers the name alone,** not the commas nor the secondary values around it, like the type of an item: “Dune ·
  Book”.
- **In the table of the entities of a type,** the titles and the numbers that lead to an entity have a solid underline
  instead, in the same pale grey, which turns the color of the text on hover and on keyboard focus (`solid`).

## Links to other sites

A web address that a user entered shows on a card, and in its preview, as a `WebLink`
(`resources/js/components/web-link.tsx`). The activity log shows it as plain text.

- **It's underlined, and opens in a new tab,** which an external link icon says, and a hidden text for screen readers.
  It has `rel="noopener noreferrer"`.
- **Its text can say anything, so a tooltip shows its real domain** on hover and on focus. Without a text, the domain
  is what shows.
- **Only `openableUrl` gives it an address:** what it refuses is plain text (see [web
  addresses](items.md#web-addresses)).

## Dialogs

- **The page behind is blurred and dimmed.** `DialogContent` and `AlertDialogContent` do it; don't override it. The
  exceptions are the [refusal dialog](#feedback) and the [duplicate dialog](#feedback): their backdrop is lighter and
  not blurred (`lightBackdrop`, in `resources/js/lib/utils.ts`), so the dialog they open over stays readable. That of
  the [larger image](#images) is darker instead.
- **Every dialog has the same frame,** except the confirmations and the [larger image](#images), which has no frame: the
  header (title, then description) with a line under it; the body, which alone scrolls on a short screen; the buttons in
  a footer with a line above it. The title and the buttons always stay in view. Build every dialog with
  `FormDialogContent`, `FormDialogBody` and `FormDialogFooter` (`resources/js/components/form-dialog.tsx`), which apply
  the frame, and never copy its classes. A form wraps both the body and the footer, with `flex min-h-0 flex-1 flex-col`,
  so its primary action stays a submit button. A dialog with nothing to confirm, like the dev toolbar's value dialog or
  a history, has no footer; a choice, like the item type picker, has only **Cancel** in its footer. A badge about the
  whole dialog, like the template the header preview uses, sits beside the title (`badge`).
- **The frame is compact:** the header `pt-5 pb-3 pl-5`, as much space above the title as to its left, with `pr-10` so
  a long title stays clear of the close button; the body `px-5 py-4` with `gap-4` between its parts; the footer
  `px-5 py-2.5`. On a phone, the header's top margin and the side margins narrow to 12 px: `pt-3 pl-3` for the header,
  `px-3` for the body and the footer.
- **Width:** `sm:max-w-lg` by default; `wide` (`sm:max-w-2xl`) for a wide form like the item form, or the Layout
  dialog and step, whose card fits it; `extraWide` (`sm:max-w-4xl`) for the header dialogs, whose templates need the
  room, and for the wizard's Header step only; `narrow` (`sm:max-w-sm`) for a small choice like the item type picker,
  whose list keeps its own `p-3`; `className` for another width, like `sm:max-w-xl` for the Google sign-in dialog. Each
  stays one column.
- **A confirmation** (`AlertDialogContent`) is small and doesn't scroll: no lines, `p-5` around its content and
  `gap-4` between its parts.
- **A dialog opened from another one** stacks over it (UI SDK nested dialogs), and the outer one keeps what was typed
  in it. UI SDK renders a dialog in place, inside the outer dialog's form and the text its trigger sits in, so give the
  inner one `container={bodyContainer()}` (`resources/js/lib/utils.ts`, the page's body): its form stays out of the
  outer one, and its text doesn't take the color of a muted description, like the Google sign-in dialog's steps. When
  both hold a form, also stop the inner one's submit event, which still bubbles up the React tree.
- **A choice between two records shown whole,** like which of two entities to keep, is two bordered cards side by side,
  one above the other on a phone. Each is a native radio button with its label around the whole card, so that a click
  anywhere chooses it. The one chosen has a darker border, and a badge on each says what becomes of it (`MergeDialog`,
  in `resources/js/components/entities/merge-dialog.tsx`).

### Buttons of an edit dialog

An edit dialog changes something in one go, like the Google settings dialog.

- The primary action comes first, then **Cancel**, aligned left. It is in red when it leads to a deletion, like
  **Merge**.
- On a phone they stack at full width, primary on top. `FormDialogFooter` lays them out.
- When there are other ways to do the primary action, like **Add and copy**, an arrow joined to its button opens them in
  a menu, each with a muted line that explains it (`AddButton`, in `resources/js/components/items/add-button.tsx`). The
  button itself always does the usual action: the last choice isn't remembered. The menu opens above the button and
  stays within the dialog. Join controls with `ButtonGroup` (`resources/js/components/ui/button-group.tsx`).
- The primary action stays disabled until something differs from what the dialog opened on: `form.isDirty` with
  `useForm`, the `isDirty` slot prop with `<Form>`. Changing a value back disables it again. The exception is a
  dialog that opens on a generated default, like **Header** when the stored header has no template: saving the
  default is itself the change, so the primary action is enabled at once.

### Dialogs in steps

A dialog in steps (a wizard) guides the creation of something that takes several steps, like a new item type.

- The title names the whole task, like **New item type**. The description gives the step and its title:
  `common.step` (“Step 1 of 4 – Item type definition”).
- Buttons are named after the step they lead to. At the left: **Cancel** on the first step, then the previous step
  with an arrow (**← Definition**). At the right: the next step with an arrow (**Properties →**), or the final action
  like **Create** on the last step.
- On a phone they stay side by side, each half of the width: `FormDialogFooter steps` lays them out, with
  `sm:mr-auto` on the left button.
- Each step validates before moving on. A rule only the server knows, like a taken slug, is checked by the button to
  the next step with Precognition (`form.validate({ only: [...] })`), so the error shows on its own step.
- Editing later opens one step alone, as an edit dialog. Its title names the step and what it edits, like “Definition
  of Books”; its description is the step's title, without the step number.
- A step whose purpose isn't obvious from its name says what it is for in one sentence, in the dialog's description,
  so it stays in view: on a second line under the step in the wizard, and instead of the step's title in its edit
  dialog, like **Header** and **Layout**.
- Escape and a click outside don't close it (`dismissible={false}`), so the steps already filled aren't lost; its
  close button and **Cancel** still do.

## Menus

- **A card with more than three actions groups them in a menu,** on every screen size: the most used action and the
  delete button stay on the card, and the rest go in a `DropdownMenu` opened by a ghost button with a chevron, each item
  with its icon. The card of an item type or an entity type keeps **Edit** and the delete button, and puts
  **Properties**, **Header**, **Sort title** and **Layout** in **Configure ▾** (`type-list.tsx`). An item's card is the
  exception, with five actions and no menu, since they fit on a phone: **Edit** and **Copy** at the left, with their
  labels, and at the right the open, history and delete buttons, as muted icons close together (`item-card.tsx`). While
  items are [selected](#lists), a single button replaces these three.
- **A menu item lights up only under the pointer,** or when it has focus during keyboard navigation. Style it with the
  `highlighted:` variant (`resources/css/app.css`), not `data-highlighted:`: hovering an item gives it focus, so
  `data-highlighted` stays on the last item hovered after the pointer leaves it.
- **A menu item's keyboard shortcut** shows at its right with `DropdownMenuShortcut`, only on devices with a fine
  pointer (`hidden pointer-fine:inline`): a phone has no keyboard. It is written as the device writes it, like
  `Alt+Shift+D`, or `⌥⇧D` on Apple devices.
- **A choice among a few options in a menu** is one row: its label at the left, in the menu items' text style, and at
  the right the menu's own radio items drawn as a segmented control of icons (`DropdownMenuSegmentedRadioGroup` of
  `DropdownMenuSegmentedRadioItem`s), the group named by the label (`aria-labelledby`) and each icon by its
  `aria-label`. Choosing applies at once and keeps the menu open; the Left and Right arrows also move within the row.
  A `SegmentedControl` can't be used there: the menu's arrow keys skip it and Tab closes the menu. The account
  menu's **Theme** row is the example (`app-layout.tsx`); its panel, which isn't a menu, has a `SegmentedControl`.

## Lists

- **Empty state** (`EmptyState`, in `resources/js/components/empty-state.tsx`): an icon in a muted circle, a title, a
  short description and a button to create the first one. On a page it sits in a dashed-border block; in a dialog,
  without a border. A list nobody creates from, like the activity log, has no button, unless its [filters](#filters)
  hide everything.
- **A second list under the page's own,** like the shared properties under the item types, has an `h2`, a muted
  sentence, its rows in one bordered block and an outline button under them that adds one. Without any row, the title,
  the sentence and the button are enough.
- **Adding to a page's list:** once the list has items, a dashed box after the last one adds a new one, instead of a
  button in the page header. It doesn't move when the list is reordered. A list with an order of its own is the
  exception, like the lists that a user [sorts](#sort-order): a new item doesn't go at the end, where the dashed box
  would sit, so a button in the page header, at the right of the title, adds instead (`flex flex-wrap items-end
  justify-between gap-4` around the `h1` and the button).
- **Cards that lead to pages,** like the types on **Entities**, are each one whole link: a `Card` in a `Link`, with a
  muted chevron at its right and no button. A long name wraps. Several short ones, like the entities that link to
  another, are rows in one bordered block, under the muted name of their group. A row that leads nowhere has no chevron.
- **Pagination** goes under the list, in its column: **Previous** and **Next**, with “Page 2 of 5” between them
  (`Pagination`, in `resources/js/components/pagination.tsx`). It's hidden when everything fits on one page. The page
  stays in the address (`?page=2`), so it can be reloaded or bookmarked. Changing page keeps the scroll position by
  default, which suits the activity log; a page read from its top, like **My collection** or the entities, passes
  `preserveScroll={false}`.
- **A list limited by a link from another page,** like the items of an entity, says so under the title, on every screen
  size, in the same chip as a [filter](#filters) (`FilterChip`), like “Author: Frank Herbert”. Its cross leads to the
  whole list (`EntityFilter`, in `resources/js/components/items/entity-filter.tsx`). With nothing to show, the chip
  stays above the empty state.
- **Reordering:** a grip handle (`DragHandle`, in `resources/js/components/types/drag-handle.tsx`) that you drag. Only
  the handle drags, so the rest of the row or card keeps its buttons. With fewer than two items, counted across linked
  lists, the handle is greyed out and doesn't drag. A new item goes at the end. Linked lists, like the Title and
  Subtitle zones of a header template, share one drag: an item goes from one to the other, the list it enters shows a
  solid outline, and a drop outside their container puts everything back. In a dialog, Escape during a drag, by pointer
  or keyboard, cancels only the drag, never the dialog: the component that owns the drag calls `useEscapeCancelsDrag`
  (`resources/js/hooks/use-escape-cancels-drag.ts`) with whether a drag is in progress.
- **Moving between lists,** like the properties of the Layout step: every list is a drop zone with a dashed border, even
  empty, and has an accessible name. The handle's label names what it moves (“Move Publisher”), and dnd-kit's
  announcements are translated and name the item and the list it is in. A list kept in a fixed order, like **Available
  properties**, puts what is dropped in it at its place in that order. An item placed in a list that spans its
  container, like an area of the Layout step's card, is as wide as that list; a list of chips that wrap, like
  **Available properties**, keeps them compact. The item being dragged keeps its compact size, and its drop position
  shows as a dashed outline.
- **Selecting in a list,** like the items of **My collection**, starts with an outline **Select** button, before the one
  that adds. **Select** is hidden meanwhile. There are no checkboxes: each card has a **+ Select** button at the right
  of its first actions, in place of its open, history and delete buttons. Once selected, it's **✓ Selected**, filled,
  and the card has a dark border of 2 px. What was selected stays when the page, the filters or the order change. It
  works the same in [the grid](#the-grid-of-images).
- **What is selected and its actions** are in a bordered box at the top of the list's column, from `lg` up
  (`SelectionBox`, in `resources/js/components/items/selection-panel.tsx`): the count with **Done** at its right, each
  name with a cross that removes it, **Select all (9)** with the number of matches, then the actions, the destructive
  one last, in red. Below `lg`, a bar stays at the bottom of the screen with the count, **Done** and the actions
  (`SelectionBar`), and the count opens the names and **Select all** in a panel from the bottom. An action that the
  items selected can't have is disabled, and says why under it.
- **An action on several things** opens a dialog, whose main button says how many, like **Edit 3 books**. A deletion
  asks once and names everything that goes; a long list of names scrolls in the dialog.

### The grid of images

The items of **My collection** show as cards or as a grid of images (`ItemGrid`, in
`resources/js/components/items/item-grid.tsx`):

- **Two joined icons,** **List** and **Grid**, each with a tooltip, switch between them (`DisplayToggle`). They are at
  the left of **Select** from `lg` up, and below at the right of the row of the filters and the order.
- **It has four columns** from `lg` up, three from `sm` and two on a phone.
- **A tile has the image, then the title and the subtitle** (`CardHeading` with `place="tile"`) and, on **All**, the type
  in small muted text. It has no property, action nor link to an entity: the whole tile leads to the page of the item.
- **An image is whole, as wide as its tile,** or narrower once it would be taller than 2:3. The images of a row are
  aligned at their bottom, so its titles start at the same height.
- **Without an image,** a tile shows a [missing image](#images). It alone has a grey background.
- **While selecting,** a tile has a border and the **+ Select** button of the cards at its bottom, across its width. A
  click anywhere on the tile does the same.

## Sort order

`FilteredList` also gives a list its order, when the user can change it: items and entities have one, the activity log
doesn't.

- **From `lg` up,** it's at the top of the column, above the [filters](#filters) and a separator, or alone for a list
  without filters. Two selects are joined into one control with `ButtonGroup`: what to sort by takes two thirds, under
  the **Sort by** label, then the direction, whose name is only for screen readers (`SortFields`).
- **Below `lg`,** one small select at the right of the **Filters** button has every choice in both directions, without
  group headings: “Title, A to Z”, “Date added, newest” (`SortSelect`). They stay on one row, with the icons of [the
  grid](#the-grid-of-images): the select shrinks, and cuts its text with an ellipsis. A long choice wraps in the open
  list (`WideChoices`).
- **The words fit what is sorted:** **A to Z**, **0 to 9**, **Newest** or **Oldest**, and for a yes/no the value that
  comes first, **Yes** or **No**. Another choice starts in its usual direction, which is the first of the two.
- **It applies at once,** goes back to the first page, stays in the address and in the page links, and is
  [remembered](items.md#what-each-user-chose) for the next visits.

## Filters

`FilteredList` (`resources/js/components/filters/filtered-list.tsx`) gives a list of cards, a table or
[events](#events) its filters, under its [order](#sort-order) when it has one:

- **From `lg` up,** they are in a column of 240 px at the right of the list, titled **Filters**, with **Clear all** once
  one is active or a [view](items.md#views) is chosen. The list takes the rest of the width.
- **Below `lg`,** a **Filters** button under the page's title has the number of active ones. A chip follows for each,
  like “Year: from 2000”, whose cross removes it (`FilterChip`). The button opens a panel from the right (`Sheet`) with
  the same fields, **Clear all**, and a button that says how many match, like **Show 3 books**, and only closes it.
- **Each filter has a label,** and a choice that filters nothing: an empty field, or **All**, like **All types**, first
  in a select (`FilterSelect`). A field whose filter can work in several ways, like **Exactly** or **Between**, has a
  small select at the right of its label (`FilterField`). Two dates go one under the other, each after its **From** or
  **To** (`PeriodRows`).
- **Empty and Filled come last in that small select.** Once one is chosen, it's darker and bolder there, since the
  filter applies without anything in the field. The field stays in its place, greyed out and disabled, and says **No
  value** or **Any value**. A filter that is already a select has these among its choices instead: **Empty** and
  **Filled** for a link or a gallery, **Not set** for a yes/no, whose **Yes** and **No** are its filled values.
- **The [views](items.md#views) come first,** under the **Filters** title and above a thin line: a select of their
  names, which says **Choose a view** without one chosen and is disabled without any view, joined to a **⋯** button with
  `ButtonGroup` (`ViewField`). Its menu only offers what can be done: **Save as a view…** with filters and no view
  chosen, **Rename…** and **Delete the view** with one chosen, otherwise a muted sentence that says to choose a filter
  first. The dialog that saves shows the filters it keeps as chips without a cross (`FilterLabel`).
- **They apply at once,** without a button, after a short pause while typing, and go back to the first page
  (`useFilterVisit`). They stay in the address and in the page links, so a filtered page can be bookmarked. The focus
  stays in the field.
- **The number of results is announced** to screen readers (`role="status"`), in the panel too.
- **When nothing matches,** the [empty state](#lists) says so and offers **Clear all**, not to add something.
- **What removes a filter goes away with it,** so the focus moves to the **Filters** title or button, or in the panel to
  its main button.

## Tables

- **A long list of records goes in a table** (`Table`, in `resources/js/components/ui/table.tsx`), except
  [events](#events). Cells align to the top; a cell holding sentences wraps (`whitespace-normal`). On a phone, short
  cells like a date or a name wrap too (`whitespace-normal md:whitespace-nowrap`), so the sentences keep the room they
  need.
- **A table whose rows have actions** puts them in a last column, at the right, close together: a small ghost button
  with its icon and label, like **Edit**, then the others as icon buttons, like **Copy** and a muted **History**, and
  last the delete button, a muted bin icon. An icon that is hard to guess, like that of **Merge**, has a tooltip. The
  column's header is for screen readers only (`sr-only`). The first column takes the rest of the width; it shows a title
  in medium weight with its subtitle in muted text (`CardHeading` with `place="row"`), and breaks a long word
  (`wrap-anywhere`) rather than push the actions out. Such a list sits in a column of reading width, `w-full
  max-w-prose` around the title, its button, the table and the page links, or beside its [order](#sort-order) and its
  [filters](#filters), like the entities.
- **On a phone, a row that can have more than two actions** keeps the first one, as its icon alone, like the pencil of
  **Edit**. A button with three vertical dots opens the others in a `DropdownMenu`, each with its icon and label, the
  destructive one last, in red. An action the user can't take isn't in it. `EntityActions`
  (`resources/js/components/entities/entity-actions.tsx`) is the example.
- **Every icon button of a row has an accessible name that says what it acts on,** like “Copy Frank Herbert” or “More
  actions for Frank Herbert”, and is at least 40 px wide and high on a phone (`size-10`).
- **A number in such a table** is in its own column, aligned to the right, with clear space before the actions (`pr-4
  sm:pr-10`), on the line of the buttons (`leading-10 md:leading-8`). When it counts records that a page can list, it
  links to them, [underlined](#links-to-entities), and its accessible name says what it counts, like “Frank Herbert: 1
  item”. Instead of a 0, it says **None**, muted, and isn't a link.
- **Filters** sit in a [column at the right](#filters), or in a panel below `lg`.
- **Pagination** goes under the table, as [under a list](#lists), and keeps the scroll position, except on a page read
  from its top, like the entities.
- **Nothing to show:** the [empty state](#lists) of a list.

## Charts

The [statistics](statistics.md) draw plain bars in HTML and CSS, without a library
(`resources/js/components/statistics/charts.tsx`), each chart in a `Card` with an `h2`:

- **They are only to look at:** no bar, name or number is a link, nor does anything show on hover.
- **Every chart is a `dl`:** each label and each number is a text beside its bar, so it reads without color. The bars
  are hidden from screen readers.
- **Colors are the theme's greys,** shades of `foreground`, in light and dark.
- **Bars are horizontal** (`HorizontalBars`), with their label at the left, which wraps, so that long names fit on a
  phone. Only time goes in columns (`Columns`), 12 at most. In a narrow card, a month is a single letter, with its full
  name for screen readers, and a range of years stands on its side.
- **Parts of a whole** are one bar (`PartsBar`), with each part's label, number and percentage under it.
- **An empty range between two others** keeps its place, with a 0.
- **Choosing a period** is a select at the top right of its card, and changes that card alone.
- **A long ranking** starts with a few rows, and **Show more**, an outline button under them, adds the next ones in
  place (`ShowMoreButton`, shared with the [histories](#events)).

## Events

Things that happened, like the entries of the [activity log](activity-log.md#how-an-entry-is-shown), go in a list
grouped by day, newest first, on every screen size (`Days` and `Entry`, in `resources/js/components/activity-log/`).

- **Each day** has its date in muted text above its entries, which a line separates.
- **An entry** has an icon on a tinted square, a sentence, and its time at the right. What the sentence is about is in
  bold, and a tag (an outlined `Badge` in muted text) after it says its type. A long title wraps under itself, never
  under the time.
- **The icon's color says the action:** green for added, blue for edited, red for deleted, gray for anything else
  (`actionColors`, in `action.ts`). Every event has exactly one.
- **A change shows as a diff** (`Change`): the label at the left, the old value struck through on red, an arrow, the new
  one on green. In a text or a list, only what changed is colored. Color never says it alone: it's a `<del>` struck
  through and an `<ins>`, each with “removed” or “added” for screen readers, and the text keeps a contrast of at least
  4.5:1 in both themes.
- **Other details,** like an IP address, are small muted lines under the changes.
- **The history of one item or entity** is the same list in a dialog (`HistoryDialog`). Its title names the item, so an
  entry only says **Edited**, **Added** or “Merged with” another entity, in bold, then “by” its author in muted text for
  those who may know it. Older entries load under the others with **Show more**, an outline button, rather than on
  another page. When there are none, a muted sentence says so, as while they load; when they don't load, a sentence in
  red says it, over **Try again**.

## Feedback

- **A destructive action asks first,** in an alert dialog naming what goes, with **Cancel** and a destructive button.
  One that deletes nothing but can't be undone in one step, like no longer sharing a property, asks the same way with a
  primary button (`confirmVariant` of `DeleteDialog`).
- **A successful save shows a toast.** The handler flashes it with a translation key, and the name its message shows
  if any: `toast::success("settings.google_saved")`, or `toast::success_naming("item_types.created", &name)`
  (`src/support/toast.rs`). The toast shows the name in bold. When only the page can name what was saved, like an item,
  whose title comes from `renderHeader`, the page shows the toast itself in the visit's `onSuccess`
  (`toast.success` from `@ui-sdk/react/toast`), the name in bold too.
- **A toast never covers the buttons of a dialog.** It shows at the bottom right or, on a phone, at the bottom; while a
  dialog with a `FormDialogFooter` is open on a phone, at the top (`resources/js/components/ui/sonner.tsx`).
  Below `lg`, it shows above the bar of a [selection](#lists).
- **A lost connection shows a toast,** “No connection. Try again in a moment.”, once at a time, and leaves the page as it
  is, with what was typed. `useConnectionToast` shows it for every link and form of Inertia; a form sent with
  `useJsonForm` calls `toastConnectionLost` when `isConnectionLost(error)` in its `catch`
  (`resources/js/lib/connection.ts`), not in `onNetworkError`, which also runs when an answer can't be read. A list
  that can't load keeps its own message in its place.
- **A name in a message** goes without quotes, like “Item type Books created.”. It is in bold in a toast or a
  description; a title is bold already.
- **A failed submit shakes its button** (`useShake`) once its spinner is gone, and shows the errors under their fields.
- **A refused action opens a refusal dialog** at once, over the dialog it was refused in (`RefusalDialog`, in
  `resources/js/components/refusal-dialog.tsx`), not a message in the page. Its title says what was refused, like
  “Author can’t be deleted”; its description says why, like “1 book has a value for it.”; its only button, **OK**,
  closes it and changes nothing. It is for an action refused because of what is saved, like deleting a property or an
  entity in use, whether the page or the server refuses it. A value to correct is not a refusal: its error shows
  under its field.
- **A likely duplicate asks first,** in an alert dialog over the form (`DuplicateDialog`, in
  `resources/js/components/entities/duplicate-dialog.tsx`), when what is saved may be right all the same, like a second
  author with the same name. Its title names what exists, like “Frank Herbert already exists”; **Cancel** goes back to
  the form as it was filled in, and **Add anyway**, or **Save anyway**, saves. A value that can't be accepted, like a
  taken slug, is an error under its field instead.
- **An error that the user may accept has a checkbox under its message,** like **Save despite this error** for a wrong
  ISBN (`ValueError`, in `resources/js/components/items/value-error.tsx`), when the check of a single field can itself
  be wrong. The checkbox isn't in red, the field no longer is once it's checked, and changing the value removes the
  acceptance.
- **A notice about a list in a dialog** shows in an `Alert` right after the list, not in a toast: the default variant
  with an info icon for a notice about what saving will do, like removing a property from the item header too; the
  default variant with a warning icon for a possible problem that doesn't block saving, like a last item header
  template that isn't always usable.

## Reading pages

Pages that show text to read rather than a form, like the help.

- **The content is a column of reading width,** aligned left with the header: `w-full max-w-prose`, around
  everything under the header, the title and breadcrumb included.
- **A list of pages** sits in a `Card` without padding, one full-width link per row, divided by borders, with a
  chevron at the right.
- **A page under an index** starts with a breadcrumb back to it (`components/ui/breadcrumb.tsx`).
- **Long text** is set with Tailwind's typography plugin, `prose prose-neutral dark:prose-invert`, which keeps lines
  to a comfortable reading width (about 65 characters). On a phone, inline code breaks anywhere
  (`max-md:prose-code:wrap-anywhere`), so a long address or command, alone or in a table, stays on screen.

## Pages for signed-out visitors

- **Sign-in and setup pages** are a centered card on the muted background, in `resources/js/layouts/auth-layout.tsx`:
  `AuthLayout`, or `AuthShell` around an `AuthCard` for a page that switches cards, like setup's steps. Those that
  start signing in or setup have [the logo](#the-logo) above their title; a card with an icon of its own, like a
  confirmation, doesn't.
- **A page a visitor reads**, like the help, keeps the muted background, with the name and its logo (a link to the help
  index) and a **Sign in** button above a reading column (`GuestLayout`, in `resources/js/layouts/auth-layout.tsx`). A
  page that both visitors and users open picks its layout from `auth.user`, like `helpLayout`
  (`resources/js/layouts/page-layouts.ts`): signed in, it keeps the application's header.
- **A link to the help** on a sign-in page is discreet: a small link button in muted text, in the card's footer
  (`SignInHelpLink`, in `resources/js/layouts/auth-layout.tsx`).

## The diagnostics page

The [diagnostics page](setup.md#diagnostics) looks like a card of setup, but it isn't an Inertia page: it must show when
the interface's files are missing. Its styles are by hand in `resources/views/diagnostics.html`: when the theme's colors
(`resources/css/app.css`), `AuthCard`, `LanguageToggle` or `Button` change, change them there too, and in
`resources/views/offline.html`, the page [without a connection](deployment.md#without-a-connection).

- **One line per check,** separated by borders: a green check mark when it is correct, a red X for a problem, a gray dash
  when it can't be checked yet.
- **A problem says what is wrong, in red, then what to do,** with each command or setting to copy in a block of its own,
  which wraps rather than scrolls.
- **Color never says the state alone:** the icon changes too, and a text that only screen readers get names it.

## Examples

- **Example values follow the [demo data](dev-toolbar.md#demo-data),** in the interface, the docs and the help, like
  Dune by Frank Herbert, published by Chilton Books. The previews take theirs from `sampleValues` (see [the Layout
  step](item-types.md#the-layout-step)); a new example goes in the demo data first, except the number of a text with a
  [format](item-types.md#formats): every format shows the same example, which isn't Dune's. Those of an entity
  type describe Dune's author, Frank Herbert, instead.
