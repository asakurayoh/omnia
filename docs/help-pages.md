# Help pages

The help is the documentation for the people who use, administer and install Omnia. Its pages are Markdown files in
`docs/help/`, readable on the repository and, from the avatar menu's **Help**, in the application. Each signed-in user
sees the pages their permissions allow, in the application's language.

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
| `permission` | Optional. The [permission](permissions.md) a user needs to read it; without it, every signed-in user does |

The title, the only `#` heading, is the page's title in the index. Pages are for the reader, in their language and with
the labels the interface shows them; each keeps to one Diátaxis type (a tutorial, a how-to guide, a reference or an
explanation). French pages are in Quebec French. Pages for whoever installs Omnia, in the `installation` section, need
`manage settings`, since they can only be read in the application once Omnia is set up.

Links stay within the help, so they work in both places:

- another page by its file name, with an optional anchor: `[Sign in](sign-in.md#with-google)`;
- a heading of the same page: `[…](#with-google)`;
- or a full URL, like `https://resend.com`.

A page links only to pages its readers may read: pages for everyone, or pages that need the same permission as itself.
A link to a page that needs another permission would answer `404` to readers without it.

Anchors are GitHub's: the heading in lowercase, spaces turned into hyphens, punctuation dropped.

## How it is built

`build.rs` reads every page when the application is compiled, renders it to HTML with
[pulldown-cmark](https://docs.rs/pulldown-cmark) (tables and GitHub's extensions on), and generates the `PAGES` and
`SECTIONS` that `src/help.rs` includes. The binary holds the help; nothing is read from disk at runtime.

It fails the build, naming the file, when:

- a page is missing in one language, or its `section`, `order` or `permission` differ between languages;
- the front matter is missing, has an unknown key or section, or the title is missing or repeated;
- two headings of a page have the same anchor;
- a link points to a page or an anchor that doesn't exist, or to another file than a help page;
- a link points to a page that needs a permission the linking page doesn't need.

The rendering adds an `id` to each heading and turns links to pages into `/help/<slug>`. Raw HTML in a page goes
through unchanged: the pages are part of the code, not user input.

In the development environment, saving a page rebuilds and restarts the server (`nodemon.json` watches `docs/help/`).

## Routes

| Route | Handler | What |
| --- | --- | --- |
| `GET /help` | `help_pages::index` | The pages the user may read, grouped by section in their order (`Help/Index`) |
| `GET /help/{page}` | `help_pages::show` | One page: its `section`, `title` and `html` (`Help/Show`) |

Both are for signed-in users. A page the user may not read answers `404`, like a page that doesn't exist. Permissions
come from `User::permission_names`, read on every request.

`Help/Show` renders the HTML with Tailwind's typography plugin (`prose`), and sends clicks on links to other help pages
through Inertia instead of reloading the application.

`tests/help.rs` checks who sees what and that every `permission` exists.
