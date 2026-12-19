# Authentication

Omnia has no passwords and no self sign-up. People sign in with Google or with a one-time code sent by email, and only
users who already exist can sign in. The first user is created by [setup](setup.md); an administrator adds the others.

The `users.password` column exists only because the framework's `Authenticatable` derive requires one. It is always
`NULL`, and no route reads or writes it.

## Who may see what

Routes live in `src/routes/web.rs`, in three layers:

| Routes | Middleware | Who |
| --- | --- | --- |
| `/setup` | none | anyone, until the first administrator exists ([setup](setup.md)) |
| `/login`, `/login/code`, `/auth/google/*` | `redirect_to_setup`, `RedirectIfAuthenticated` | guests; signed-in users go to `/` |
| everything else | `redirect_to_setup`, `Authenticate` | signed-in users; guests go to `/login` |

Admin-only pages also check `is_admin` with a policy (see `docs/settings.md`).

`sessions::create` is the login page (`#[laravel::auth::page(login)]`), and `dashboard::show` is the home page
(`#[laravel::auth::page(home)]`). `POST /logout` (`sessions::destroy`) logs out and clears Inertia's history, so the
back button can't show pages from the session.

## The login page

`/login` shows each way to sign in only when it can work:

- **Google**: when an administrator has entered a Google OAuth client in the settings (`Setting::has_google`).
- **One-time code**: when emails reach people (`support::mail::delivers`). That is any mailer but `log`, or any
  environment but production. Locally, codes appear in the logs.

When neither works, the page says so and points to `laravel google:configure`.

`/login?email=…` pre-fills the email field; the setup confirmation links there.

## Shared props

Every page receives `auth.user`, with only `id`, `name`, `email` and `is_admin` (or `null` for guests), and `locale`.
