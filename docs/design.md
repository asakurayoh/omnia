# Interface

How to build a page, add a text and use the colors. To see the layout and every component, in English or French, open
<https://omnia.ddev.site/_dev/interface>, or the same path at the [address of your worktree](development.md#worktrees).
That page exists only when `APP_ENV` is `local`.

## Build a page

1. Add its route to `src/routes/web.rs`, and its handler in `src/http/handlers/`. A page of a space goes in the group of
   `/{tenant}`; for any other page, reserve the first segment of its path: see **Spaces** in
   [AGENTS.md](../AGENTS.md#spaces).
2. In the handler, set the title of the browser tab with `head::merge(Head::new().title(..))`, which adds the name of
   the main site, then render the component with `inertia::render`. Screen readers announce this title when people arrive
   on the page, so give each page its own. Inertia doesn't update it when the address stays the same, nor after a visit with
   `replace`: a page that people can reach that way also sets its title with `<Head>`, as
   `resources/js/pages/Error.tsx` does.
3. Create the component in `resources/js/pages/`, and give it a layout from `resources/js/layouts/`:
   - `AppLayout` has the menu and the account. It needs both: `menu`, a list of `MenuSection`, and `account`, an
     `Account`. Set it as the page's `layout`, so that the menu stays in place from page to page:
     `resources/js/pages/Dev/Interface.tsx` shows how, with sample links.
   - `MainLayout` is `AppLayout` with the menu and the account of the main site, for people who are signed in. Set it the
     same way: `resources/js/pages/Home.tsx` shows how.
   - `SpaceLayout` is `AppLayout` for a page of a space. Its menu comes from the `currentSpace` prop, which
     `enter_space` shares with only the links that the role allows. It also shows the banner of a
     [visit](spaces.md#visit-a-space): `resources/js/pages/Spaces/Members.tsx` shows how.
   - `PlainLayout` has only the logo, above the content, and the banner of a visit. Wrap the content in it. `FormLayout`
     adds a title, for a page with a single form, like the sign-in.

   A new layout puts the content in `<main tabIndex={-1}>`, so that it can take the focus.
4. A page of the main site has an address in each language, and the other language's redirects to it. Declare both in
   `src/support/addresses.rs`, add them to `MAIN_SITE` there, then add a route for each to a group of `src/routes/web.rs`
   that has the `in_current_language` middleware: pick the one for who can open the page: guests only,
   people who are signed in, superadmins, or anyone, like the pages of the links sent by email. A handler has a single route, so the French one calls it from a closure. A page of a space with fixed words, like
   `/{tenant}/settings`, works the same way, in the language of the space: add it to `SPACES` instead.
   When both languages have the same word, like `/{tenant}/journal`, a single route is enough, and the address stays out
   of `SPACES`.

   To link to a page of the main site without parameters, also add it to `for_pages()` and to
   `resources/js/hooks/use-addresses.ts`: `useAddresses()` then gives the right address. For an address with parameters, build the link in the handler with `Address::with` and
   pass it to the page, as `src/http/handlers/admin/spaces.rs` does. For a page of a space, use `Address::in_space` or
   `Address::in_space_with`, as `src/http/handlers/members.rs` does.
5. In `AppLayout`, start with a `PageHeader`: the title, with an optional line above it, a count and the main action.
6. Don't move the focus yourself: when people come from another page, `resources/js/lib/page-changes.ts` moves it to the
   content, unless a field with `autoFocus` already has it. A page is new when its path or its component changes. The
   first load is left to the browser.
7. Give `preserveState` to the links and forms that only change the query string, like a filter or a page number
   (`?status=read`). They announce nothing, and the focus stays in place. Without `preserveState`, Inertia builds the
   content again and the focus is lost. When what people pressed can be gone afterwards, like the button of a row or a link
   to the next page, call `focusContent`, from `resources/js/lib/focus.ts`, in `onSuccess`.
8. Check the page at 360, 768, 1024 and 1440 px, then with the keyboard alone. At 320 and 360 px, also check it with text
   twice as large: add `html { font-size: 200% }` in the browser's developer tools. The page must not scroll sideways.

The menu is at the left from 1024 px, which is `lg:` in Tailwind. Below, two buttons open the menu and the account in a
panel, and whatever people press is at least 44 px high. The components already follow this rule.

## Use a component

The components are in `resources/js/components/ui/`. They come from [shadcn/ui](https://ui.shadcn.com), rewritten for
our colors, sizes and languages. Before you add one, check that none there does the job. Then start from shadcn's source,
keep only what you need, and show it on `/_dev/interface`.

- `Field` ties a control to its label, help and error. Put an `Input` in it, or a `Textarea` for several lines.
- `Checkbox` is a box with its own label, so it goes without a `Field`. A form sends nothing for a box that isn't checked:
  give its `bool` `#[serde(default)]` in the handler.
- `Table` becomes a list of rows below 1024 px, with the name of the column beside each value. When large text leaves no
  room, the name goes above the value. Put the buttons of a row in `Actions`, from the same file, and
  `Actions` directly in the cell: below 1024 px, a button with no room beside what precedes it goes on the next line. From
  1024 px, buttons also go on the next line, and one wider than its column wraps between its words, never inside one.
- `SortableTable` is a `Table` whose rows change their order, with a handle to drag and two buttons for the keyboard and
  screen readers. Give it the order of `useSavedOrder`, which saves each change at once, as
  `resources/js/pages/Spaces/ItemTypes/Index.tsx` does.
- `AddressField`, in `resources/js/components/address-field.tsx`, is the field for the address of something that has a name.
  `useSuggestedAddress` makes a new address follow that name.
- `IconChoice`, in `resources/js/components/icon-choice.tsx`, is the field to choose [one of the
  icons](item-types.md#add-an-icon), with a search.
- `ConfirmDialog`, in `resources/js/components/confirm-dialog.tsx`, is a button that sends something after a
  confirmation. `DeleteDialog`, in `delete-dialog.tsx` beside it, is the one that deletes the row.
- `Pager`, in `resources/js/components/pager.tsx`, links the pages of a list whose newest entries come first. The handler
  gives it the `path`, the `current` page and the `last` one, as `src/http/handlers/journal.rs` does.
- `toast('..')`, from `sonner`, shows a message for a moment, on pages with `AppLayout`: at the bottom right on a
  computer, under the header, and the banner of a visit, below 1024 px. On pages with `MainLayout` or `SpaceLayout`, a
  handler shows one on the next page with `inertia::flash("toast", lang::get!(".."))?`. A page with another layout
  renders `<Toaster />` and calls `useFlashToast()` for that, as `resources/js/pages/Spaces/Language.tsx` does.
  The Tab key goes through the messages like the rest of the page, and Alt+T goes to them at once. A message that goes
  away with the focus gives it back to what had it before, or to the content when that is gone. Always use our
  `<Toaster />`: the one of `sonner` stops the Tab key at its messages.
- Icons come from [Lucide](https://lucide.dev/icons). A button with only an icon needs an `aria-label`.

## Add a text

Every text exists in English and in French (Quebec), and the French says "tu". The English text is the key of its
translation in `lang/fr.json`.

1. Write the English text where it appears:

   | Where | How |
   | --- | --- |
   | Page | `t('Go to the home page')`, with `const t = useTranslate()` from `@/i18n` |
   | Rust code | `lang::get!("Go to the home page")` |
   | Email view | `{{ __("Go to the home page") }}` |
   | Email subject | `#[mail(subject = "Omnia can send emails")]` |
   | Validation | `.message("..")`, `label = ".."`, `field.reject("..")`, `invalid = ".."` and `.invalid("..")` |

2. Add its French translation to `lang/fr.json`.

A value goes in a placeholder: `t('Hello :recipient,', { recipient: name })`. In Rust and in views, a text that depends on
a number uses `lang::choice!` or `trans_choice`: `lang/fr.json` has its forms under the English plural. Pages have no
such function yet.

When you use a text of Laravel itself, like the message of a validation rule, add its translation too, and list it in
`FRAMEWORK_TEXTS` in `tests/translations.rs`.

The checks fail when a translation is missing, empty, unused or without its placeholders. They can't see Laravel's own
texts, nor a text written without these functions, so never write one directly in a page.

The server chooses the language: the one of the space or, outside a space, the one of the main site, chosen during the
[setup](accounts.md). Until then, `/setup`
follows the browser. `APP_LOCALE` in `.env` changes neither.

The page of an invitation, `/invitation`, is an exception: it has one address for both languages, and uses the language
of the space.

## Use the colors

`resources/css/app.css` gives each role its color. Use the role, like `bg-card` or `text-muted-foreground`, never the
color itself, so that another palette can be added later. Two places keep their own colors: the icon of the browser tab,
`public/images/logo.svg`, and the preview of emails, `/_dev/mail`.

| Role | For |
| --- | --- |
| `background`, `foreground` | The page and its text |
| `card` | Cards, fields and floating menus |
| `muted-foreground` | Secondary text |
| `border` | Borders. It is the default color of `border` |
| `input` | The border of fields, darker so that an empty field is easy to find |
| `primary`, `primary-foreground` | The main button and its text |
| `badge`, `badge-foreground` | Badges, the banner of a visit, and their text |
| `brand` | The accent. On the page, its contrast is too low for text, icons and the focus |
| `destructive` | Errors, and buttons that remove something |
| `overlay` | What dims the page behind a dialog or a panel |
| `ring` | The focus. It changes by itself in the menu |
| `sidebar`, `sidebar-accent` | The menu and its current link |
| `sidebar-foreground`, `sidebar-strong`, `sidebar-muted` | The text of the menu: normal, strong, and discreet for titles and counts. The last one is too pale on the current link |

Text needs a contrast of at least 4.5:1, the focus, icons and the border of fields 3:1. The interface has a light appearance only: don't use
`dark:`.

## Use the logo

The logo is the O of "Omnia", with a shadow inside. In a page, use `Wordmark`: it takes the color of the text, and screen
readers read "Omnia". The icon of the browser tab is a simpler version, without the shadow, which is lost at that size:
light on a dark square, so that it shows on any browser.

The name of the application is always "Omnia", so write it as is. `APP_NAME` changes nothing. The main site has a name of
its own, "Omnia" until a superadmin [changes it](accounts.md#change-the-installation-settings): the tab titles get it by
themselves, and an email gets it as its sender when you wrap it in `FromSite`, as `src/jobs/send_sign_in_code.rs` does.
