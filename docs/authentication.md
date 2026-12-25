# Authentication

Omnia has no passwords and no self sign-up. People sign in with Google or with a one-time code sent by email, and only
users who already exist can sign in. The first user, an administrator, is created by [setup](setup.md); there is no
way to add other users yet.

The `users.password` column, which the framework's `Authenticatable` derive requires, signs nobody in: no route accepts
a password. It is `NULL` until an email change sets it to the hash of a random text, which [ends every
session](profile.md#how-the-sessions-end) of the user.

## Who may see what

Routes live in `src/routes/web.rs`, but for those of the installation, in `installation.rs`. They have these layers:

| Routes | Middleware | Who |
| --- | --- | --- |
| `/setup` | none | anyone, until the first administrator exists ([setup](setup.md)) |
| `GET /login`, `/auth/google/*` | `redirect_to_setup`, `RedirectIfAuthenticated` | guests; signed-in users go to `/` |
| `POST /login`, `/login/code` | the same, `require_mail_delivery`, and `protect_against_spam` on `POST /login/code` | guests, when codes can be delivered |
| `/email-confirmations/*`, `/email-reversions/*` | `redirect_to_setup`, `require_mail_delivery` | anyone with a signed link ([profile](profile.md#using-a-link)) |
| `/help`, `/help/{page}` | `redirect_to_setup`, and `sign_in_for_restricted_help` on `/help/{page}` | anyone for public pages; guests sign in for the others ([help pages](help-pages.md#routes)) |
| `/manifest.webmanifest`, `/sw.js`, `/offline` | none, not even a session | anyone ([installing Omnia](deployment.md#installing-omnia)) |
| `/assistants`, `/oauth/authorize` | `redirect_to_setup`, `require_assistants`, `Authenticate` | signed-in users, once [AI assistants](mcp.md) are enabled |
| `/mcp`, `/oauth/token`, `/.well-known/oauth-*` | `require_assistants`, no session; the `AssistantTokens` guard on `/mcp` | [AI assistants](mcp.md#routes), with their tokens |
| everything else | `redirect_to_setup`, `Authenticate` | signed-in users; guests go to `/login` |

Admin pages also check a permission with a policy (see [permissions](permissions.md)).

`sessions::create` is the login page (`#[laravel::auth::page(login)]`), and `collection::show` is the home page
(`#[laravel::auth::page(home)]`). `POST /logout` (`sessions::destroy`) logs out and clears Inertia's history, so the
back button can't show pages from the session.

## The login page

`/login` shows each way to sign in only when it can work:

- **Google**: when an administrator has entered a Google OAuth client in the settings (`Setting::has_google`).
- **One-time code**: when emails reach people (`support::mail::delivers`). That is any mailer but `log` and
  `mailpit`, or any environment but production; locally, codes arrive in Mailpit. When codes can't be delivered, the
  code routes answer `404` too (the `require_mail_delivery` middleware). When the code form is hidden, the
  page's `honeypot` prop is `null` (see [one-time codes](#one-time-codes)).

When neither works, the page says so and shows the command to run, `sudo -u omnia ./omnia google:configure` (see
[settings](settings.md#from-the-command-line)). It is the production form, shown in DDEV too, where a developer runs
`ddev laravel google:configure` instead.

**Need help?**, under the sign-in and code forms, opens the public [help page](help-pages.md#routes) on signing in.

`/login?email=…` pre-fills the email field; the setup confirmation and a confirmed [email change](profile.md)
link there.

## Shared props

Every page receives `auth.user`, with only `id`, `name`, `email`, `theme`, `permissions` and what shows their
[picture](profile.md#the-picture) (or `null` for guests), `locale`, and what the header's links need:

- `collectionMenu`, the `plural` and `slug` of every item type, in the administrators' order, and the `count` of the
  user's items of that type, for the [pages of their collection](items.md#the-page) and their
  [statistics](statistics.md); empty for guests;
- `hasEntityTypes`, whether an entity type exists, for the [Entities link](entities.md#the-list-of-the-types); `false`
  for guests;
- `hasAssistants`, whether [AI assistants](mcp.md) are enabled, for the **Assistants** link of the account menu; `false`
  for guests.

Signed-in users also get `isbnRanges`, once: see [the table of ISBNs](item-types.md#the-table-of-isbns).

A page prop with the same key as a shared prop replaces it, which is why `collectionMenu` isn't named `itemTypes`, a
prop of some pages. `permissions` lists the names of every permission the user's roles give them (see
[permissions](permissions.md)).

## One-time codes

The logic lives in `src/actions/login_codes.rs`; the handlers only call it.

`POST /login/code` is behind a honeypot ([`spatie-laravel-honeypot`](https://github.com/spatie/laravel-honeypot-rust),
in `src/http/middleware/spam.rs`) that turns simple bots away. Both forms that post there, on the login page and on the
code page, render two hidden fields from their `honeypot` prop: a trap that must stay empty, and an encrypted token
from when the page was rendered. A request that fills the trap, or lacks a valid token under 24 hours old, goes back to
the page it came from without reaching the handler: no email, no error, nothing counted. `src/app.rs` sets the
shortest and longest time accepted between rendering and submitting (`minimum_age` and `maximum_age`, overriding
`HONEYPOT_SECONDS` and `HONEYPOT_MAX_SECONDS`) to zero and 24 hours, so a person who autofills the address and submits
at once, or comes back to a tab left open, still gets a code. `HONEYPOT_ENABLED=false` turns the honeypot off (see the
[server reference](help/en/server-reference.md#environment-variables)).

1. `POST /login/code` (`login_codes::store`) takes an email, lowercased. If a user has that email, it emails a code
   (`LoginCode`, queued, in the application's language). Either way, it keeps the email in the session
   (`login.email`) and redirects to `/login/code`, so the response doesn't reveal whether an account exists. The code
   is generated and hashed before the address is looked up, so both cases also take about as long.
2. `GET /login/code` (`login_codes::create`) asks for the code. It shows when another code may be sent (`resendIn`,
   in seconds) and the code's lifetime.
3. `POST /login` (`sessions::store`) checks the code against the email in the session, logs the user in (remembered)
   and redirects to the page they first asked for, or `/`.

Codes:

- are 6 characters from the same alphabet as the [setup token](setup.md) (no 0/O, 1/I/L);
- ignore case, spaces and dashes when typed or pasted;
- are kept only as a bcrypt hash, in the cache, for 10 minutes;
- work once (taking the code out of the cache settles two simultaneous submits).

Limits, all in `laravel::rate_limit` (so in the cache store):

| What | Limit | When reached |
| --- | --- | --- |
| Codes sent to one address | 1 a minute and 5 an hour | No email; the page counts down to the next allowed send |
| Code requests from one visitor, any email | 30 an hour | `errors.too_many_attempts` on the email field |
| Wrong codes for one address | 5 an hour | The code is discarded: `errors.code_attempts` |

Limits count a visitor by IPv4 address, or by the whole `/64` network of an IPv6 one, which a single connection gets
(`support::network`); the activity log and the server's logs keep the exact address. Unknown email addresses are
counted the same way as known ones. Sending a new code resets the wrong-code count.

Emails are queued, so a queue worker must run (`ddev start` starts one; in production, run `queue:work`). Locally,
`MAIL_MAILER=mailpit` delivers them to [Mailpit](installation.md#email) (`ddev mailpit`); with `MAIL_MAILER=log`, they
appear in the worker's logs (`ddev logs -f`).

## Google

Google sign-in uses the OAuth client an administrator saved in the [settings](settings.md) (or with the
`google:configure` command), not `.env`. Until there is one, the Google routes answer `404` and the login page hides
the button. The logic lives in `src/actions/google_sign_in.rs`; the handlers only redirect.

1. `GET /auth/google/redirect` (`google_sessions::create`) sends the user to Google's account chooser
   (`prompt=select_account`, plus `hd=<domain>` when a Workspace domain is set, which only narrows the chooser).
2. `GET /auth/google/callback` (`google_sessions::store`) gets the profile from Google and signs in:
   - the user linked to this Google account (`users.provider` and `users.provider_id`), even if its address changed
     at Google;
   - otherwise the user whose email is the Google account's **verified** address, which links the two. A user already
     linked to another Google account is never relinked.

It never creates users. Everything else goes back to `/login` with a message:

| Case | Status |
| --- | --- |
| No user for this Google account, or its address isn't verified | `errors.google_unknown` |
| A Workspace domain is set and the account isn't one of its accounts (Google's `hd` claim) | `errors.google_domain` |
| The user cancelled at Google | none |

The link is made in a transaction that finds the user by email and locks their row (`lock_for_update`), the lock an
[email change](profile.md#using-a-link) also takes. Without it, a Google account could be linked just after the owner of
the account undid an email change, and keep signing in as them, since a linked account no longer needs a matching email.
A sign-in that waited for the lock no longer finds a user by the address that was just replaced, by either link of an
email change or by `user:email`, and is refused with `errors.google_unknown`.

Tests use `social::fake()`; it also covers the client passed with `.client(...)`.

## Activity

Sign-ins and sign-outs (`sessions::destroy`) are recorded in the `security` [activity
log](activity-log.md#what-is-recorded), with their network address. Wrong codes and refused Google accounts go to the
[server's logs](activity-log.md#refused-sign-ins) instead.
