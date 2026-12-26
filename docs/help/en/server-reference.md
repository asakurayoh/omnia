---
section: installation
order: 6
permission: manage settings
---

# Server reference

The commands, processes and environment variables of an Omnia server. To install one, see
[Install Omnia on a server](install.md).

## Commands

Run them in Omnia’s folder, as the `omnia` user that Omnia runs as: `sudo -u omnia ./omnia <command>`.

| Command | What it does |
| --- | --- |
| `setup:token` | Shows the setup token, creating it the first time. Refuses to run once the administrator exists, or when no key can read the token anymore |
| `setup:token --regenerate` | Replaces the setup token, even one it can’t read |
| `google:configure` | Sets up Google sign-in: shows the steps, then asks for the client ID, the secret and the optional domain, and checks them with Google |
| `google:configure --client-id=… --client-secret=… --domain=…` | The same, without questions, for scripts |
| `google:disable` | Turns Google sign-in off, after a confirmation, even when no key can read the secret anymore |
| `google:disable --force` | The same, without confirmation |
| `user:email <current> <new>` | Gives the account using the current address the new one, after a confirmation, for someone who lost their email and can’t sign in anymore. Unlinks its Google account, signs it out everywhere and disconnects its AI assistants. See [Get back into Omnia](recover-access.md#someone-lost-their-email-or-google-account) |
| `user:email <current> <new> --force` | The same, without confirmation |
| `images:regenerate` | Makes again, from the originals, the reduced images that the pages show, for instance after [restoring a backup](backup.md#restore) without them or [updating Omnia](install.md#update-omnia). It can run while Omnia is in use |
| `isbn:update` | Downloads the table that places the hyphens of ISBNs right away, instead of waiting for the scheduler’s weekly run. When it changed, corrects the titles that show an ISBN |
| `migrate --force` | Updates the database’s tables, after installing or updating Omnia |
| `key:generate --show` | Prints a new encryption key, for `APP_KEY` |
| `queue:work` | Runs the queue worker, which sends the emails |
| `schedule:run` | Runs the scheduled tasks that are due; run it every minute |
| `schedule:list` | Lists the scheduled tasks |
| `activitylog:clean --force` | Deletes every activity log entry older than a year right away. Unlike the scheduler’s daily run, it also deletes the old changes in the history of the items and entities that still exist. `--days=30` keeps only the last 30 days |
| `activitylog:clean <log> --force` | The same, for one log only, which spares the histories: `security`, `users`, `settings`, `item_types` or `entity_types` |

`google:configure`, `google:disable` and `user:email` end with status `1` when nothing was saved or the confirmation was
declined. `setup:token` ends with status `1` once the administrator exists, or when it can’t read the token, which
`--regenerate` fixes. `images:regenerate` ends with status `1` when an original is missing or can’t be read: it names
the item, the entity or the user and the file, keeps the reduced images it had, and goes on with the others.
`isbn:update` ends with status `1` when the table can’t be downloaded, or when Omnia refuses the file: it keeps the one
it has.

Never run `db:seed` on a server: it fills Omnia with demo data and a demo administrator, skipping setup. It is for
development only.

## Processes

| Process | Command | Why |
| --- | --- | --- |
| Web server | `./omnia` | Serves the application. Downloads, from `gravatar.com` over HTTPS and without a proxy, the picture of the users who [chose their Gravatar](profile.md#use-your-gravatar); without access to that site, they see the user icon |
| Queue worker | `./omnia queue:work` | Sends the emails: sign-in codes and email changes |
| Scheduler | `./omnia schedule:run`, every minute, from a systemd timer or cron | Deletes, every day, expired email change requests, the images sent for a gallery more than a day ago and never saved, and activity log entries older than a year, except those of the items and entities that still exist. Disconnects, every hour, the AI assistants unused for 90 days, and deletes the images they prepared but never added. Downloads, every week, the table that places the hyphens of ISBNs, from `www.isbn-international.org`; without access to that site, Omnia keeps the table it has |

## Environment variables

Set them in the environment of Omnia’s processes, or in a `.env` file in its folder. The environment wins over the
file.

| Variable | Required | Description |
| --- | --- | --- |
| `APP_ENV` | Yes | `production` |
| `APP_DEBUG` | Yes | `false`, so errors don’t show their details to visitors |
| `APP_URL` | Yes | Omnia’s public address, like `https://omnia.example.com`. Google’s redirect URI and the address to give to AI assistants are built from it. An assistant on the Internet, like claude.ai, needs it to be reachable from there, over HTTPS. To connect any assistant, the server must itself reach the Internet over HTTPS, without a proxy |
| `APP_KEY` | Yes | Encrypts the sessions and the secrets saved in the settings. Never change it without listing the old one in `APP_PREVIOUS_KEYS` |
| `APP_PREVIOUS_KEYS` | No | Former values of `APP_KEY`, separated by commas, still accepted to read what they encrypted |
| `DATABASE_URL` | Yes | The PostgreSQL database, like `postgres://user:password@host:5432/omnia` |
| `LOG_CHANNEL` | No | Where the logs go: `stderr` by default; `stderr,daily` also writes a file a day in `storage/logs/` |
| `LOG_LEVEL` | No | The least important messages logged: `info` by default, `debug` for more, `warn` or `error` for less. `error` leaves out the refused sign-ins. `info,rmcp=warn` leaves out the several lines written for each message of an AI assistant |
| `FILESYSTEM_DISK` | No | Where the images of the items, the entities and the users’ profiles go: `local` by default, in `storage/app/private/`, which only Omnia serves, an item’s to its owner, an entity’s to signed-in users and a profile’s to its user. Leave it unset: `public` would open them to anyone with their address |
| `SESSION_DRIVER` | Yes | `database`, so that signing out ends the session on the server. Unset, the sessions live in the browsers’ cookies, and a copy of a cookie keeps working after its owner signs out |
| `CACHE_STORE` | Yes | `database`, so that the sign-in codes and the limits on attempts survive a restart. Unset, they live in the web server’s memory |
| `SERVER_HOST`, `SERVER_PORT` | No | Where the web server listens; `127.0.0.1` and `8000` by default |
| `TRUSTED_PROXIES` | Behind a proxy | The addresses or networks of the reverse proxy or load balancer, separated by commas, like `10.0.0.0/8`, or `*` |
| `MAIL_MAILER` | For email | `resend` |
| `RESEND_API_KEY` | For email | The Resend API key |
| `MAIL_FROM_ADDRESS`, `MAIL_FROM_NAME` | For email | The sender of Omnia’s emails; the address must be in a domain verified at Resend. The name is `Omnia` by default |
| `HONEYPOT_ENABLED` | No | `false` turns off the trap that turns bots away from the sign-in code forms |

Google sign-in is not an environment variable: it is saved in the [settings](settings.md).
