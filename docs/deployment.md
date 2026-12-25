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
  would take the `s3` feature of `laravel-rust`. A reverse proxy must let forms of 12 MB through, which also
  covers the files that an [AI assistant](mcp.md) sends.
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
- **The name is always Omnia,** in the pages, the emails and the installed application: `src/app.rs` gives it to the
  framework's configuration too. Only the emails' sender can have another one, with `MAIL_FROM_NAME`. The session cookie
  and the cache prefix are the framework's `laravel_session` and `laravel_cache_`. An `APP_NAME` left in `.env` changes
  no text, but still names both: removing it signs everyone out once.
- **The scheduler** runs the daily cleanups of expired [email changes](profile.md) and of
  [activity log](activity-log.md#retention) entries older than a year, except the history of the items and
  entities that still exist. Every week, it also updates the [table of
  ISBNs](item-types.md#updating-the-table), for which it needs to reach `www.isbn-international.org`.
  `./omnia schedule:list` shows the tasks. Every hour, it also cleans up after the [AI assistants](mcp.md#cleaning-up).
- **Gravatar:** Omnia must reach `gravatar.com` over HTTPS, without a proxy, for the users who chose [their
  picture](profile.md#gravatar) there. Without it, they see the user icon.
- **AI assistants** are off until an administrator enables them. A hosted one, like claude.ai, must reach `APP_URL` from
  the Internet, over HTTPS. Omnia itself must reach the Internet over HTTPS, without a proxy, to open the document that
  says who an assistant is (see [connecting](mcp.md#connecting)). `LOG_LEVEL=info,rmcp=warn` in `.env.example` keeps the
  SDK of the MCP server from writing three lines per message.
- **Never `db:seed`.** It installs the application with the [demo administrator](dev-toolbar.md#demo-data), with
  demo item types, entity types, entities and items in their collection, instead of yours, skipping setup.
- Google sign-in is not configured in the environment: an administrator enters the OAuth client in the
  [settings](settings.md) page.

## Installing Omnia

A browser can install Omnia as an application, with its own icon and window (see the help, [Install Omnia on your
device](help/en/install-on-device.md)). Nothing in the interface offers it. Browsers ask for HTTPS, except on
`localhost`, both to install it and to run its service worker; without HTTPS, Omnia works in the browser all the same.

These routes (`src/routes/installation.rs`) are public, answer before setup too, and start no session. They are served
with `Cache-Control: no-cache`, so that a new version applies at once.

| Route | What |
| --- | --- |
| `GET /manifest.webmanifest` | The name, the icons and the language of the installed application, which opens on `/` in a window of its own (`manifests::show`) |
| `GET /sw.js` | The service worker, which shows the page below (`service_workers::show`) |
| `GET /offline` | The page without a connection (`offline_pages::show`) |

The icons are files in `public/`, made from the [logo](design.md#the-logo). `resources/views/app.html` links them, with
the manifest.

### Without a connection

The service worker (`resources/views/service-worker.js`) keeps a single page on the device, the one that says there is
no connection. It shows it only when opening or reloading a page can't reach the server. It handles no other request and
keeps nothing else: no page, file, data nor image. An answer of the server, even an error, always shows as it is.

The page (`resources/views/offline.html`, filled in by `src/offline.rs`) holds its styles, its logo and its texts, since
nothing else can load, and names nobody.

The script holds a hash of the page. When the page changes, with a new version or another language, the script changes
too: the browser installs the new one, which takes over at once, keeps the new page and deletes the old one.
`useServiceWorker` (`resources/js/hooks/use-service-worker.ts`) registers it on every page, and looks for a new one when
the language changes; browsers look by themselves on each full page load.

Inside Omnia, where links and forms don't load a page in full, a lost connection shows a [toast](design.md#feedback)
instead.
