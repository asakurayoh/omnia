# First-run setup

A fresh Omnia has no users. Until the first administrator exists, every page redirects to `/setup`
(`redirect_to_setup` middleware), where the person installing Omnia picks the application language and creates the
administrator account. This page describes how setup works; the steps to follow are in the help:
[Getting started](help/en/getting-started.md#2-create-the-administrator). The [activity log](activity-log.md) starts
after setup: neither its tokens nor the first administrator are in it.

When the installation has a problem, the [diagnostics page](#diagnostics) shows instead of setup.

## The setup token

Anyone who reaches a fresh instance could otherwise claim it, so setup asks for a token that only someone with access
to the server can read:

```sh
ddev laravel setup:token               # shows the token, creating it the first time
ddev laravel setup:token --regenerate  # replaces it, for instance if it leaked
```

In production, run the binary as the user Omnia runs as: `sudo -u omnia ./omnia setup:token`.

- The token is 12 characters from an alphabet without look-alikes (no 0/O, 1/I/L), shown in groups of four
  (`4Q7P-K2ZD-9XWM`). Case, spaces and dashes don't matter when typing it.
- It is stored encrypted (with `APP_KEY`) in the `settings` row and deleted once setup is complete.
- When no key decrypts it anymore, after `APP_KEY` changed, `setup:token` refuses to show it and points to
  `--regenerate`, which replaces it without reading it. Until then, every page leads to the
  [diagnostics page](#diagnostics).
- It is never written to the logs.
- No token is accepted before one has been generated.
- Each address, or `/64` network for IPv6, may try 5 tokens a minute, on "Continue" and on the final submit together.
- Once an administrator exists, the command refuses to run and `/setup` redirects to `/login`.

## The flow

`/setup` is a single page with three cards, switched on the client:

1. **Language and token.** The English | Français toggle translates the page immediately. The token's help shows the
   production command, `sudo -u omnia ./omnia setup:token`. "Continue" sends the token to `POST /setup/token`
   (`setup_tokens::store`), which only checks it: a wrong token stays on this step with its error.
2. **Administrator account.** Name and email. The email is the one used to sign in, with Google or a one-time code.
3. **Confirmation.** Shown after a successful submit, with a button to `/login` (email pre-filled).

Buttons stay disabled until their required fields are filled, and shake when the server rejects the step.

Steps 1 and 2 are then submitted together to `POST /setup`, which checks the token again. If it fails there (it was
regenerated meanwhile, say), the user goes back to step 1 with the error and keeps what they typed in step 2.

Both steps go through `src/actions/setup.rs`. `setup::complete` runs in a transaction that locks the `settings` row, so
two concurrent submits can't both create an administrator. Inside it, it checks that no user exists and that the token
matches, then:

- creates the administrator, with the `admin` [role](permissions.md) (email lowercased and marked verified);
- saves the language;
- deletes the token.

The confirmation is shown from a flashed `setup.completed_email`; reloading the page afterwards leads to `/login`.

## Diagnostics

`/setup/diagnostics` checks the installation and says what to fix. Any problem blocks setup.

| When | What shows |
| --- | --- |
| Before setup, with a problem | `/setup` redirects to the page. A page that fails shows it in place, with a status 503 |
| Before setup, without a problem | The setup page, directly. The diagnostics page still opens at its address |
| After setup | The page opens at its address, for users with `manage settings`. An error 500 stays an error 500 |
| While the database doesn't answer | The page, for everyone: Omnia can't tell whether setup is done |

`src/actions/diagnostics.rs` runs the checks. Each one catches its own error, so that a failure never hides the others,
and a check that depends on a failed one is `Needs`. The raw errors go to the logs only. Beyond the obvious:

- **Database tables** compares the `migrations` table with the names that `build.rs` lists from `database/migrations/`.
  The packages' migrations are in `PACKAGE_MIGRATIONS`, by hand: a test fails when one is missing.
- **Interface files** also accepts Vite's development server (`public/hot`), except in production.
- **Sessions and cache** and **Public address** only matter in production.
- The queue worker and the scheduler aren't checked: nothing records that they run.

**The page uses nothing of what it checks**: no session, cookie, setting, built asset or JavaScript. So it isn't an
Inertia page, but a view with its own styles, `resources/views/diagnostics.html`, which the binary holds.
`src/diagnostics.rs` has its texts. It never shows a value of the installation, since anyone may read it.

The `show_diagnostics` middleware (`src/http/middleware/diagnostics.rs`) decides when it shows. It is global, and runs
before the framework's `TrustHosts`, which refuses with a 400 the addresses other than `APP_URL`'s. A page that works
costs it nothing. Once setup is done, it lets `/setup/diagnostics` through to an ordinary route.

Every query and command waits at most 5 seconds for a connection to the database, a free one included
(`src/config/database.rs`), instead of the framework's 30: otherwise, the page would take as long to show.

To add a check, add it to `Check`, `Problem` and `run`, give it its texts, write a test in `tests/diagnostics.rs`, and add
it to the table of `docs/help/en/troubleshooting.md` and of its French version.
