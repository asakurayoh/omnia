# Deployment

What a production server needs beyond the framework's own deployment guide (`deployment.md` in the installed
`laravel-rust` docs).

## Environment

Set these as the server's environment variables (they take precedence over a `.env` file), so they survive
redeployments:

| Variable | Why |
| --- | --- |
| `APP_ENV=production`, `APP_DEBUG=false` | |
| `APP_URL` | The public URL. Google's redirect URI is built from it, so it must match what is registered in the Google Cloud console |
| `APP_KEY` | Encrypts sessions **and** the secrets saved in the `settings` table (Google client secret, setup token). Keep it stable; when rotating, list the old key in `APP_PREVIOUS_KEYS` |
| `DATABASE_URL` | |
| `MAIL_MAILER=resend`, `RESEND_API_KEY`, `MAIL_FROM_ADDRESS`, `MAIL_FROM_NAME` | Sign-in codes are emailed through [Resend](https://resend.com). The sender's domain must be verified in Resend |
| `TRUSTED_PROXIES` | Behind a load balancer or ingress: its addresses or networks, comma-separated (like `10.0.0.0/8`), or `*`. Without it, every client seems to come from the proxy, and the per-address limits on setup tokens and code requests would apply to everyone at once |

With `MAIL_MAILER=log` in production, codes would only reach the logs, so the login page hides the code form and the
code routes answer `404`.

Google sign-in is not configured here: an administrator enters the OAuth client in the settings page (see
[settings](settings.md)).

## Processes

- The web server: the application binary with no arguments.
- A **queue worker**: `./omnia queue:work`. Sign-in codes are queued emails; without a worker, nobody receives one.
- Migrations on each deploy: `./omnia migrate --force`.

## First run

On an empty database, every page leads to `/setup`. On the server, run `./omnia setup:token`, open `/setup`, enter the
token, pick the language and create the administrator (see [setup](setup.md)).

If nobody can sign in later (no Google client and email not working), set up Google from the server with
`./omnia google:configure`.
