# Dev toolbar

A round amber button in the bottom-left corner of every page opens shortcuts for testing Omnia quickly. It exists only
when `APP_ENV=local`: everywhere else its routes are not registered (they answer 404) and the `devToolbar` shared prop
is `null`, so nothing is shown. Nothing its shortcuts do is in the [activity log](activity-log.md), signing in as a user
included; what that user then does is.

When the button is in the way, hide it with its **Hide dev toolbar** shortcut, by pressing `Alt+Shift+D` (`⌥⇧D` on Apple
devices), or by adding `?dev_toolbar=hide` to any page's address. Bring it back with `Alt+Shift+D` again, the toast's
**Undo**, or `?dev_toolbar=show`. The choice lasts for the browser session, signed in or out. A browser driven by
automation, like Playwright for [pull request evidence](pull-request-evidence.md) and
[issue mockups](issues.md#add-mockups), hides the button until `?dev_toolbar=show`. Hiding it changes nothing else: its
`/_dev` routes keep working.

The button stays above every dialog, not blurred or dimmed by its backdrop, and works while one is open, for example
to read the sign-in code email while testing a flow in a dialog. Its menu and the dialogs it opens (confirmations,
values to copy) open over the dialog, and closing them goes back to it, with what was typed in it.

## Shortcuts

| Shortcut | Shown | What it does |
| --- | --- | --- |
| New setup token | Before setup | Replaces the [setup token](setup.md#the-setup-token) and shows it, ready to copy. |
| Get a sign-in code | On `/login/code` | Shows a new [one-time code](authentication.md) for the address waiting there. |
| Sign in as | Once set up, signed out | Signs in at once as the only user, or as the one picked in a submenu. |
| Sent emails | With `MAIL_MAILER=mailpit` | Opens this checkout's [Mailpit](installation.md#email) in a new tab: the emails the application really sent, sign-in codes included. |
| Email previews | Always | Opens the [email previews](#email-previews): every email the application sends, filled with made-up data. |
| Logs | Always | Opens the [logs](#logs) of the application. |
| Add a fake Google client | Without a Google client | Saves a made-up client without asking Google, so the login page offers Google. |
| Remove the Google client | With a Google client | Erases the Google client, like `google:disable`. |
| Hide dev toolbar | Always | Hides the button for the session, then shows a toast with **Undo** and how to bring it back. On a computer, the menu shows its keys, `Alt+Shift+D` (`⌥⇧D` on Apple devices). |
| Language | Always | Switches the application language, and computes again the titles that show a [date](item-types.md#precision-of-a-date). |
| Theme | Always | Signed in, changes the user's [theme](profile.md#the-theme), like the account menu but without an entry in the activity log. Signed out, forces light or dark in this browser, or follows the device again. |
| Clear the activity log | Always | Empties the [activity log](activity-log.md), the histories of items and entities included, after a confirmation, then says so in its dialog. |
| Fill with demo data | Always | Empties the database and the uploaded images like Reset, Google client included, but keeps the language, then fills it with the [demo data](#demo-data) and signs in as its administrator, after a confirmation. |
| Reset the application | Always | Empties the database and the uploaded images, signs everyone out, then shows a new setup token on `/setup`. |

Some behaviours to know:

- **Sign-in codes are stored hashed**, so the emailed code can't be read back. The toolbar's code replaces it, and the
  emailed one stops working. It skips the limit on sending codes.
- **Clicking Google with the fake client** ends on a Google error page: the client only exists to show the button.
- **Reset empties every table but `migrations` and the [roles and permissions](permissions.md) the migrations create
  (`roles`, `permissions`, `role_has_permissions`); it doesn't rerun the migrations.** After editing a migration, still
  run `ddev laravel migrate:fresh`, which leaves the files of the [images](images.md#deleting) behind. Reset also sets
  the language back to English, the default.
- **Signed in, the theme is the user's, on the server:** the toolbar saves it like the account menu, through
  `PUT /_dev/theme`, so both always show the same choice. **Signed out, it is kept in the browser** (`omnia.theme` in local
  storage), to see the public pages in another theme than the device's; signed in, the user's theme wins over it, and
  the forced one comes back after signing out. The script in `resources/views/app.html` applies either before the first
  paint (see [The theme](profile.md#the-theme)).
- **Hiding the button is kept in the session** (`dev_toolbar.choice`, `hidden` or `shown`), so signing out, or a new
  browser session, forgets it, and the button shows again, except in an automated browser. Signing in keeps it.
  `?dev_toolbar=hide` and `show` redirect to the same address without the parameter, so a reload or a copied link
  doesn't apply it again.

## Demo data

The demo data installs the application with one administrator, **Demo User** (`demo@example.com`), three item types,
**Books**, **Records** and **Films**, and four [entity types](entity-types.md), **Authors**, **Countries**,
**Publishers** and **Actors**, each with a header and a card layout. There are nine [authors](entities.md), four
countries, four publishers and six actors. Each publisher [links to its
country](entity-types.md#properties-that-link-to-entities). Only authors [allow an
image](entity-types.md#allowing-an-image), and **David Revoy** has a [portrait](images.md#demo-data). All the entities
but the actors have a [page](entity-types.md#a-dedicated-page). The administrator's collection has eleven items, seven
books, two records and two films. Three have a [cover](images.md#demo-data), under a free license: **Ada & Zangemann**,
**Pepper&Carrot, Book 3** and **Open Goldberg Variations**; the others show the grey rectangle. A book links to its
authors, several if needed, and to its publisher: **Good Omens** has two authors, and **Foundation** none, so its card
falls back to a shorter template. A film links to its actors, with the [role](item-types.md#a-value-for-each-entity) of
each: in **The Matrix**, Keanu Reeves has two. Books and films share a [two-way
property](item-types.md#two-way-properties), Sequel to and Prequel to, which links **Dune**, **Dune Messiah** and
**Children of Dune**. Books place it, then Publisher, ISBN and Website in the left column, Read in the right one, and
Summary then Photos across the card; Records place Label at the left and Speed at the right; Films place Sequel to at
the left and Actors across the card; the other properties stay available. **Pepper&Carrot, Book 3** and **Ada &
Zangemann** have a [web address](items.md#web-addresses), the second with its own text, and a
[gallery](images.md#galleries) of ten photos. **Dune** and **Good Omens** have an [ISBN](item-types.md#formats) of 13
digits, and Foundation one of 10, all it shows under its header. A book's header shows the name and the nationality of
its authors, and its card the name and the city of its publisher, as [fields](item-types.md#fields-of-an-entity). A
film's year is [secondary](item-types.md#rendering), beside its title. Authors show Nationality as the subtitle, with
Nationality, Birth year and Biography in the layout; Countries show Continent as the subtitle, with Continent and
Capital in the layout; Publishers show the name and the continent of their country as the subtitle, with City in the
layout; Actors have only Nationality, in the layout. The previews' example values follow **Dune**'s (see [the Layout
step](item-types.md#the-layout-step)) and its author's. It lives in `demo_data` (`database/seeders/mod.rs`), which both
the toolbar's shortcut and the default seeder call: without the toolbar, `ddev laravel migrate:fresh --seed` gives the
same application, in English. Add new demo data to `demo_data`.

The [activity log](activity-log.md) records none of it, so it is empty after the shortcut or the seeder.

## Logs

`/_dev/logs` shows the last 200 entries of the application's logs, newest first, and refreshes every two seconds. Each
has its time, its level, the request, command, job or task it comes from, its message and its other values, like the
status of a request or the causes of an error. Filter them by level, or search their text; both stay in the address. The
page leaves out its own requests, which would fill the list.

The logs come from the server, the queue worker, the scheduler and the console commands. What Cargo and Vite print, like
a compilation error, is only in `ddev logs -f`.

Locally, `src/config/logging.rs` writes the logs to `storage/logs/`, one JSON file a day, beside what `LOG_CHANNEL` asks
for. `LOG_LEVEL` sets what they hold, for example `LOG_LEVEL=info,laravel::mail=debug` for a line per email sent (see
“Logging” in the framework's docs). The page reads the last 8 MB of the two latest files, so it may not find an older
entry: search the files themselves, kept for 14 days (`LOG_DAILY_DAYS`).

## Email previews

`/_dev/mail` opens full screen, outside the application's menu. It lists every email on the left, by subject and view
name, and shows the selected one on the right, without sending anything. A link at the top goes back to the
application. Above the email, three switches choose:

- **the language**, English or French, the application's by default;
- **the format**, the HTML body or the plain text sent beside it;
- **the width**, desktop or a 375 px phone.

The selected email, language and format stay in the URL, so a reload or a shared link shows the same thing. The
preview stays white in dark mode, like in a mail client. Its links point to made-up email changes, so they don't
work.

Every email must have a preview. `PREVIEWS` in `src/mail.rs` lists them, each with its view name and a function that
builds it from made-up data through its real constructor. When you add an email, add it there too: the
`every_email_view_has_a_preview` test fails for a view in `resources/views/mail/` that `PREVIEWS` lacks.

## Where it lives

- Routes: `src/routes/dev.rs`, all under `/_dev`, registered in `src/app.rs` when `DevToolbar::enabled`
  (`src/config/dev_toolbar.rs`). Their `skip_activity_log` middleware keeps what they do out of the
  [activity log](activity-log.md): keep new shortcuts in that group.
- Handlers: `src/http/handlers/dev/`. A value to show (a token or a code) is flashed as `devToolbar`, which the
  toolbar shows in a dialog with a Copy button. Emptying the tables and filling them with the demo data is
  `src/actions/dev.rs`; the demo data itself is in `database/seeders/mod.rs`.
- Logs: `src/actions/dev_logs.rs` reads the files, `src/http/handlers/dev/logs.rs` and
  `resources/js/pages/Dev/Logs.tsx` show them.
- Sent emails: `DevToolbar::mailpit_url` builds Mailpit's address from `DDEV_PRIMARY_URL`, with DDEV's default ports
  (8026, or 8025 without HTTPS).
- Email previews: `PREVIEWS` in `src/mail.rs`, `src/http/handlers/dev/mail_previews.rs` and
  `resources/js/pages/Dev/MailPreviews.tsx`.
- Interface: `resources/js/components/dev-toolbar.tsx`, which the browser downloads only where the toolbar is enabled.
  `DevToolbarLayout` (`resources/js/layouts/dev-toolbar-layout.tsx`), around every page, loads it and also holds the
  page's toasts. It is the default layout (`resources/js/app.tsx`); a page with its own `layout` replaces the default,
  so the layouts in `resources/js/layouts/page-layouts.ts` start with it. `AboveModals`
  (`resources/js/components/above-modals.tsx`) keeps the button and its menu above dialogs.
- Hiding the button: the `remember_dev_toolbar_choice` middleware (`src/http/middleware/dev_toolbar.rs`, in the `web`
  group) keeps `?dev_toolbar=hide` or `show` in the session, only where the toolbar is enabled, and the `devToolbar`
  prop carries it as `choice`. `resources/js/lib/dev-toolbar.ts` decides whether the button shows, from that choice and
  `navigator.webdriver`, and builds the addresses the action, its **Undo** and `Alt+Shift+D` visit.

`AboveModals` is the wrapper UI SDK documents for overlays from other code (“Overlays From Other Packages” in
`@ui-sdk/react`'s `docs/popups.md`). It puts the button and its menu in the browser's top layer and binds them with
`bindPersistentLayer`, so an open dialog neither covers them nor makes them inert, and pressing them doesn't close it.
The toolbar's own dialogs stay outside it: they open after the page's dialog, so they stack over it anyway, and inside
the wrapper a press on their backdrop would no longer close them.

## Tests

Tests must run with `APP_ENV=testing`, so `DEV_TOOLBAR_IN_TESTS=true` stands in for the local environment; see
`tests/dev_toolbar.rs`. The variable is ignored in any other environment, so it can't turn the toolbar on on a server.
