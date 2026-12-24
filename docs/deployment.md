# Deployment

How to put Omnia on a server is in the help, for the people who install it:
[Install Omnia on a server](help/en/install.md), with every command, process and environment variable in the
[Server reference](help/en/server-reference.md). This page adds what developers need to know about a production build.
The framework's own deployment guide (`deployment.md` in the installed `laravel-rust` docs, see
[framework documentation](installation.md#framework-documentation)) covers the rest: graceful shutdown, health checks,
load balancers.

## Build

Build on a machine or CI image with Rust and Node.js, or locally through DDEV (prefix both commands with `ddev`):

```sh
cargo build --release   # the binary: target/release/omnia
npm ci && npm run build # the frontend assets, in public/build/
```

The binary holds the migrations, the [help pages](help-pages.md) and a [table of
ISBNs](item-types.md#the-table-of-isbns), so the server only needs it next to `public/`, `resources/views/` and
`storage/`. Server-side rendering is off (`INERTIA_SSR=false`), so `npm run build` is enough.

## What production changes

- **Uploaded images** are files, on the disk `FILESYSTEM_DISK` names: `local` by default, in
  `storage/app/private/images/`. Keep `storage/` from one release to the next and back it up with the database (see
  [images](images.md)). Several servers must share that folder: the build has no `s3` disk, which
  would take the `s3` feature of `laravel-rust`. A reverse proxy must let forms of 12 MB through.
- **Compression and browser cache.** Omnia compresses its responses itself, with gzip, so the reverse proxy
  doesn't have to (`CompressionLayer`, in `src/app.rs`). The browser keeps the files of `public/build/assets/` for a
  year without asking again (`keep_built_assets`, in `src/http/middleware/assets.rs`): their names change with their
  content.
- **Email.** `log` and `mailpit` (the default in `.env.example`, which only works in the
  [development environment](installation.md#email)) are not real mailers: without `MAIL_MAILER=resend`, the login page
  hides the code form (see [the login page](authentication.md#the-login-page)) and emails can't be changed.
- **Sessions and cache.** `.env.example` and the install guide set `SESSION_DRIVER=database` and
  `CACHE_STORE=database`. Unset, the framework falls back to `cookie` sessions and the per-process `memory` cache:
  a copy of a session's cookie keeps working after its user signs out, and the login codes and rate limits are lost on
  every restart. An email change ends every session [with any driver](profile.md#how-the-sessions-end).
- **Proxies.** `TRUSTED_PROXIES` lists the proxies in front of Omnia. Without it, every client seems to come from the
  proxy, and the per-address limits on setup tokens and code requests apply to everyone at once.
- **`APP_KEY`** encrypts sessions **and** the secrets saved in the `settings` table (see [settings](settings.md)). Keep
  it stable; when rotating, list the old key in `APP_PREVIOUS_KEYS`. If the old key is lost, `google:disable --force`
  and `setup:token --regenerate` erase or replace what it encrypted (see
  [Get back into Omnia](help/en/recover-access.md#the-encryption-key-was-lost-or-changed)).
- **`APP_NAME`** is optional. Unset, `src/app.rs` names the application "Omnia" instead of the framework's "Laravel",
  in the pages and in the emails' sender name (unless `MAIL_FROM_NAME` is set). The session cookie and the cache prefix
  still follow the framework: `laravel_session` and `laravel_cache_` without `APP_NAME`. Changing the cookie's name
  would sign every user out. Setting `APP_NAME` later also renames the cookie and the cache prefix, which signs
  everyone out once.
- **The scheduler** runs the daily cleanups of expired [email changes](profile.md) and of
  [activity log](activity-log.md#retention) entries older than a year, except the history of the items and
  entities that still exist. Every week, it also updates the [table of
  ISBNs](item-types.md#updating-the-table), for which it needs to reach `www.isbn-international.org`.
  `./omnia schedule:list` shows the tasks.
- **Never `db:seed`.** It installs the application with the [demo administrator](dev-toolbar.md#demo-data), with
  demo item types, entity types, entities and items in their collection, instead of yours, skipping setup.
- Google sign-in is not configured in the environment: an administrator enters the OAuth client in the
  [settings](settings.md) page.
