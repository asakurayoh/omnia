# Deployment

What a production server needs to run Omnia. The framework's own deployment guide (`deployment.md` in the installed
`laravel-rust` docs, see [framework documentation](installation.md#framework-documentation)) covers the rest: graceful
shutdown, health checks, load balancers.

## Build

Build on a machine or CI image with Rust and Node.js, or locally through DDEV (prefix both commands with `ddev`):

```sh
cargo build --release   # the binary: target/release/omnia, with the migrations built in
npm ci && npm run build # the frontend assets, in public/build/
```

Server-side rendering is off (`INERTIA_SSR=false`), so `npm run build` is enough.

Put the binary on the server next to `public/`, `resources/views/` and `storage/`, and start it from that directory.

## Environment

Set these as the server's environment variables (they take precedence over a `.env` file), so they survive
redeployments:

| Variable | Why |
| --- | --- |
| `APP_ENV=production`, `APP_DEBUG=false` | Hides error details from visitors |
| `APP_URL` | The public URL. Google's redirect URI is built from it, so it must match what is registered in the Google Cloud console |
| `APP_KEY` | Encrypts sessions **and** the secrets saved in the `settings` table (see [settings](settings.md)). Keep it stable; when rotating, list the old key in `APP_PREVIOUS_KEYS` |
| `DATABASE_URL` | The PostgreSQL database, like `postgres://user:password@host:5432/omnia` |
| `MAIL_MAILER=resend`, `RESEND_API_KEY`, `MAIL_FROM_ADDRESS`, `MAIL_FROM_NAME` | Sign-in codes are emailed through [Resend](https://resend.com). The sender's domain must be verified in Resend |
| `TRUSTED_PROXIES` | Behind a load balancer or ingress: its addresses or networks, comma-separated (like `10.0.0.0/8`), or `*`. Without it, every client seems to come from the proxy, and the per-address limits on setup tokens and code requests would apply to everyone at once |

Without a real mailer, nobody receives a code: the login page hides the code form (see
[the login page](authentication.md#the-login-page)). `log` and `mailpit` (the default in `.env.example`, which only
works in the [development environment](installation.md#email)) are not real mailers.

Optional: `HONEYPOT_ENABLED=false` turns off the [honeypot on the code forms](authentication.md#one-time-codes).

Google sign-in is not configured here: an administrator enters the OAuth client in the [settings](settings.md) page.

## Processes

- The web server: `./omnia`, with no arguments.
- A **queue worker**: `./omnia queue:work`. Sign-in codes are queued emails; without a worker, nobody receives one.
- The **scheduler**, from cron every minute: `* * * * * cd /path/to/omnia && ./omnia schedule:run >> /dev/null 2>&1`.
  It runs the daily cleanups of expired [email changes](profile.md) and of [activity log](activity-log.md#retention)
  entries older than a year; `./omnia schedule:list` shows the tasks. To prune the log by hand, run
  `./omnia activitylog:clean --force` (add `--days=30` to keep less).
- Migrations on each deploy, before starting the new binary: `./omnia migrate --force`.

## First run

On an empty database, every page leads to `/setup`. On the server, run `./omnia setup:token`, open `/setup`, enter the
token, pick the language and create the administrator (see [setup](setup.md)).

Never run `./omnia db:seed` on a server: it installs the application with the
[demo administrator](dev-toolbar.md#demo-data) instead of yours, skipping setup.

If nobody can sign in later (no Google client and email not working), set up Google from the server with
`./omnia google:configure` (see [settings](settings.md#from-the-command-line)).
