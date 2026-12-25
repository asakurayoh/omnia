# Help pages

The help is the documentation for the people who use, administer and install Omnia. Its pages are Markdown files in
`docs/help/`, readable on the repository and, from the account menu's **Help**, in the application. Each signed-in user
sees the pages their permissions allow, in the application's language; signed-out visitors read the public ones (see
[routes](#routes)).

The rest of `docs/` is for developers. When a change is visible to users, update the help page that covers it, or add
one.

## Writing a page

A page exists once per language, under the same file name: `docs/help/en/<slug>.md` and `docs/help/fr/<slug>.md`.
The slug is its address in the application, `/help/<slug>`. It starts with front matter, then a title:

```markdown
---
section: administration
order: 1
permission: manage item types
---

# Manage item types
```

| Key | What |
| --- | --- |
| `section` | Where the index lists it: `start`, `using`, `administration` or `installation`, in that order |
| `order` | Its place within its section |
| `permission` | Optional. The [permission](permissions.md) a user needs to read it, or several separated by commas, any of which is enough, like `manage item types, manage entity types`; without it, every signed-in user reads it |
| `public` | Optional, `true` or `false` (the default). `true` lets signed-out visitors read it too; never with `permission` |

The title, the only `#` heading, is the page's title in the index. Pages are for the reader, in their language and with
the labels the interface shows them; each keeps to one Diátaxis type (a tutorial, a how-to guide, a reference or an
explanation). French pages are in Quebec French; type ordinary spaces before `:` and inside `« »`, the build makes them
non-breaking (see [French typography](localization.md#french-typography)). Pages for whoever installs Omnia, in the
`installation` section, need `manage settings`, since they can only be read in the application once Omnia is set up.
Mark a page `public` only when it helps someone who can't sign in, like **Sign in**.

Links stay within the help, so they work in both places:

- another page by its file name, with an optional anchor: `[Sign in](sign-in.md#with-google)`;
- a heading of the same page: `[…](#with-google)`;
- or a full URL, like `https://resend.com`.

A page links only to pages its readers may read:

- a public page links only to public pages (a visitor would be sent to sign in);
- a page without a permission links only to pages without one, public or not (a reader would get a `404`);
- a page with permissions links to those, or to pages that each of its permissions lets read. So **Manage item types**
  links to **Property types**, which either type permission lets read, but not the other way around: **Property types**
  names **Manage item types** in bold, without a link.

Anchors are GitHub's: the heading in lowercase, spaces turned into hyphens, punctuation dropped.

## How it is built

`build.rs` reads every page when the application is compiled, renders it to HTML with
[pulldown-cmark](https://docs.rs/pulldown-cmark) (tables and GitHub's extensions on), and generates the `PAGES` and
`SECTIONS` that `src/help.rs` includes. The binary holds the help; nothing is read from disk at runtime.

It fails the build, naming the file, when:

- a page is missing in one language, or its `section`, `order`, `permission` or `public` differ between languages;
- the front matter is missing, has an unknown key or section, or the title is missing or repeated;
- a page is both `public` and needs a `permission`;
- two headings of a page have the same anchor;
- a link points to a page or an anchor that doesn't exist, or to another file than a help page;
- a public page links to a page that isn't public;
- a link points to a page that some readers of the linking page have no permission to read.

The rendering adds an `id` to each heading and turns links to pages into `/help/<slug>`. On French pages, it turns the
space before `:` and inside `« »` into a non-breaking one in the text and the title, never in code or raw HTML. Raw HTML
in a page goes through unchanged: the pages are part of the code, not user input.

In the development environment, saving a page rebuilds and restarts the server (`nodemon.json` watches `docs/help/`).

## Routes

| Route | Handler | What |
| --- | --- | --- |
| `GET /help` | `help_pages::index` | The pages the reader may read, grouped by section in their order (`Help/Index`) |
| `GET /help/{page}` | `help_pages::show` | One page: its `section`, `title` and `html` (`Help/Show`) |

Both answer signed in or not, once Omnia is set up (`redirect_to_setup`). For a signed-out visitor, the index lists the
public pages only; visitors find the help from the sign-in pages (see
[design](design.md#pages-for-signed-out-visitors)). A page that doesn't exist answers `404`, for everyone. For a page
that exists:

| Reader | Public page | Page without a permission | Page that needs a permission |
| --- | --- | --- | --- |
| Signed-out visitor | Shown | Sent to sign in, then back to the page (`Redirect::intended`) | The same |
| User with one of its permissions | Shown | Shown | Shown |
| User without any of them | Shown | Shown | `404`, like a page that doesn't exist |

`help::Page::readable_by` holds these rules, for a `Reader`: a visitor, or a user with their permissions. The handlers
use it, and so does the `sign_in_for_restricted_help` middleware, on `/help/{page}` only: it hands an existing page a
visitor may not read to `Authenticate`, which remembers the page and sends the visitor to sign in. Permissions come
from `User::permission_names`, read on every request.

Both pages use `helpLayout` (`resources/js/layouts/page-layouts.ts`), which picks the frame from the shared `auth.user`:
[`appLayout`](design.md#the-header) for a user, and `GuestLayout` (`resources/js/layouts/auth-layout.tsx`) for a
visitor, the sign-in pages' background with the name and its logo, which leads to the help index, and a **Sign in**
button.

`Help/Show` renders the HTML with Tailwind's typography plugin (`prose`), and sends clicks on links to other help pages
through Inertia instead of reloading the application.

`tests/help.rs` checks who sees what, that every `permission` exists, and the non-breaking spaces of French pages.
