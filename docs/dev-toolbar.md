# Dev toolbar

A round amber button in the bottom-left corner of every page opens shortcuts for testing Omnia quickly. It exists only
when `APP_ENV=local`: everywhere else its routes are not registered (they answer 404) and the `devToolbar` shared prop
is `null`, so nothing is shown.

## Shortcuts

| Shortcut | Shown | What it does |
| --- | --- | --- |
| New setup token | Before setup | Replaces the [setup token](setup.md#the-setup-token) and shows it, ready to copy. |
| Get a sign-in code | On `/login/code` | Shows a new [one-time code](authentication.md) for the address waiting there. |
| Sign in as | Once set up, signed out | Signs in at once as the only user, or as the one picked in a submenu. |
| Add a fake Google client | Without a Google client | Saves a made-up client without asking Google, so the login page offers Google. |
| Remove the Google client | With a Google client | Erases the Google client, like `google:disable`. |
| Language | Always | Switches the application language. |
| Theme | Always | Forces light or dark, or follows the system again. |
| Reset the application | Always | Empties the database, signs everyone out, then shows a new setup token on `/setup`. |

Some behaviours to know:

- **Sign-in codes are stored hashed**, so the emailed code can't be read back. The toolbar's code replaces it, and the
  emailed one stops working. It skips the limit on sending codes.
- **Clicking Google with the fake client** ends on a Google error page: the client only exists to show the button.
- **Reset empties every table but `migrations`; it doesn't rerun the migrations.** After editing a migration, still run
  `bin/dev laravel migrate:fresh`. Reset also sets the language back to English, the default.
- **The theme is kept in the browser** (`omnia.theme` in local storage), not on the server. The script in
  `resources/views/app.html` applies it before the first paint.

## Where it lives

- Routes: `src/routes/dev.rs`, all under `/_dev`, registered in `src/app.rs` when `DevToolbar::enabled`
  (`src/config/dev_toolbar.rs`).
- Handlers: `src/http/handlers/dev/`. A value to show (a token or a code) is flashed as `devToolbar`, which the
  toolbar shows in a dialog with a Copy button. Emptying the tables is `src/actions/dev.rs`.
- Interface: `resources/js/components/dev-toolbar.tsx`, the default layout of every page (`resources/js/app.tsx`).

## Tests

Tests must run with `APP_ENV=testing`, so `DEV_TOOLBAR_IN_TESTS=true` stands in for the local environment; see
`tests/dev_toolbar.rs`. The variable is ignored in any other environment, so it can't turn the toolbar on on a server.
