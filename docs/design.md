# Interface

How to build a page, add a text and use the colors. To see the layout and every component, open
<https://omnia.ddev.site/_dev/interface>, in English or French. That page exists only when `APP_ENV` is `local`.

## Build a page

1. Create the component in `resources/js/pages/`, and render it from its handler with `inertia::render`.
2. Set the title of the browser tab in the handler: `head::merge(Head::new().title(..))` adds the name of the
   application.
3. Give the page a layout from `resources/js/layouts/`:
   - `AppLayout` has the menu and the account. Set it as the page's `layout`, so that the menu stays in place from page
     to page: `resources/js/pages/Dev/Interface.tsx` shows how.
   - `PlainLayout` has only the logo, for people who aren't in a space. Wrap the page's content in it.
4. In `AppLayout`, start with a `PageHeader`: the title, with an optional line above it, a count and the main action.
5. Check the page at 360, 768, 1024 and 1440 px, then with the keyboard alone.

The menu is at the left from 1024 px, which is `lg:` in Tailwind. Below, two buttons open the menu and the account in a
panel, and whatever people press is at least 44 px high. The components already follow this rule.

## Use a component

The components are in `resources/js/components/ui/`. They come from [shadcn/ui](https://ui.shadcn.com), rewritten for
our colors, sizes and languages. Before you add one, check that none there does the job. Then start from shadcn's source,
keep only what you need, and show it on `/_dev/interface`.

- `Field` ties a control to its label, help and error.
- `Table` becomes a list of rows below 1024 px.
- `toast('..')`, from `sonner`, shows a message for a moment, on pages with `AppLayout`.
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

2. Add its French translation to `lang/fr.json`.

A value goes in a placeholder: `t('Hello :recipient,', { recipient: name })`.

The checks fail when a translation is missing, empty, unused or without its placeholders. They can't see a text written
without these functions, so never write one directly in a page.

The server chooses the language, from `APP_LOCALE` in `.env`.

## Use the colors

`resources/css/app.css` gives each role its color. Use the role, like `bg-card` or `text-muted-foreground`, never the
color itself: another palette will only have to change the roles.

| Role | For |
| --- | --- |
| `background`, `foreground` | The page and its text |
| `card` | Cards, fields and floating menus |
| `muted-foreground` | Secondary text |
| `border` | Borders. It is the default color of `border` |
| `primary`, `primary-foreground` | The main button and its text |
| `badge`, `badge-foreground` | Badges and their text |
| `brand` | The accent. On the page, its contrast is too low for text, icons and the focus |
| `destructive` | Errors, and buttons that remove something |
| `ring` | The focus. It changes by itself in the menu |
| `sidebar`, `sidebar-accent` | The menu and its current link |
| `sidebar-foreground`, `sidebar-strong` | The text of the menu, normal and strong |

Text needs a contrast of at least 4.5:1, the focus and icons 3:1. The interface has a light appearance only: don't use
`dark:`.
