---
section: installation
order: 5
permission: manage settings
---

# Troubleshooting

Solutions to the problems an administrator may meet on an Omnia server. For problems signing in as a user, see
[Sign in](sign-in.md#when-it-doesnt-work).

## Server logs

Most answers start in Omnia’s logs. Omnia writes them to its standard error output (`LOG_CHANNEL=stderr`, the
default), from the `info` level up (`LOG_LEVEL=info`). Read them where your service manager collects that output:

- with the systemd units of [Install Omnia on a server](install.md#5-run-it-as-services):
  `sudo journalctl -u omnia -u omnia-worker -u omnia-scheduler --since today`, or with `-f` to follow them;
- in a container: `docker logs <container>`.

To see more, set `LOG_LEVEL=debug` in the `.env` file and restart Omnia. Set it back to `info` afterwards: the
`debug` level writes a lot.

Each refused sign-in is a line there, at the `warn` level, that says “Sign-in refused”. It gives the email address
tried, the method (`Code` or `Google`), the IP address and the reason: `CodeInvalid` for a wrong or expired code,
`GoogleUnknown` for a Google account that no user has, or `GoogleDomain` for one outside the Workspace domain. So that
nobody can fill the logs, there are at most 20 an hour for an IP address (a `/64` network for IPv6), and none after 5
wrong codes in an hour for an email address.

## Omnia isn’t ready yet

The **Diagnostics** page lists what stops Omnia from working. It shows instead of setup until everything is fixed, and
whenever Omnia can’t reach its database, even after setup.

1. For each red X, do what the page says. A gray dash is a check that waits for another problem to be fixed.
2. If you changed the `.env` file, restart Omnia: `sudo systemctl restart omnia omnia-worker`, or, if
   you started it by hand, stop it with Ctrl+C and start it again.
3. Select **Check again**. Once everything is correct, Omnia opens.

The page checks:

| Check | What must be true |
| --- | --- |
| **Encryption key** | `APP_KEY` holds a complete key, and so does each of `APP_PREVIOUS_KEYS` |
| **Database** | PostgreSQL 18 or later answers at `DATABASE_URL`, and accepts Omnia’s user |
| **Database tables** | Every migration has run |
| **Saved secrets** | The encryption key can read the setup token and the Google client secret |
| **Interface files** | `public/build/` holds the built interface |
| **Image storage** | Omnia can write in its `storage/` folder |
| **Sessions and cache** | `SESSION_DRIVER` and `CACHE_STORE` are `database` |
| **Public address** | You opened the page at the address in `APP_URL` |
| **A way to sign in** | Omnia can send emails, or Google sign-in is set up |

The page doesn’t check that the queue worker and the scheduler run. It never shows the values of your settings: the
cause of an error is in the [server logs](#server-logs).

To check an Omnia that works, open `/setup/diagnostics` after its address. After setup, only an
administrator can.

## The sign-in page doesn’t offer a code

Omnia offers codes only when it can send emails: `MAIL_MAILER` must be `resend`. See
[Set up email delivery](email.md).

## Codes or confirmation links never arrive

1. Check that the queue worker runs (`./omnia queue:work`): it sends every email.
2. Check the sender: `MAIL_FROM_ADDRESS` must be in a domain verified at Resend, and `RESEND_API_KEY` valid.
3. Look for errors from Resend in the queue worker’s logs: `sudo journalctl -u omnia-worker` (see
   [Server logs](#server-logs)).
4. Check that the person’s address is the one of their Omnia account: Omnia doesn’t send codes to unknown addresses,
   and doesn’t say so.

## Google says “redirect_uri_mismatch”

The OAuth client at Google doesn’t have Omnia’s redirect URI. Copy it from **Settings** > **Google sign-in** >
**Configure** > **How do I get these credentials?**, and add it under **Authorized redirect URIs** in the Google Cloud
console. Check that `APP_URL` is Omnia’s real public address: the URI is built from it.

## “No account uses this Google address”

Omnia only signs in existing accounts. The person’s Google account must have the email address of their Omnia account.

## Everyone hits “Too many attempts”

Omnia limits sign-in attempts per visitor’s IP address, or per `/64` network for IPv6. Behind a reverse proxy
without `TRUSTED_PROXIES`, every visitor seems to come from the proxy and shares one limit. Set `TRUSTED_PROXIES` to the
proxy’s address. See the [Server reference](server-reference.md#environment-variables).

## Links in emails point to the wrong address

The links are built from `APP_URL`: set it to Omnia’s public address, with `https://`, and restart Omnia.

## Every page shows a server error

If the [server logs](#server-logs) name a column, like “error occurred while decoding column google_client_secret”,
`APP_KEY` changed. See [Get back into Omnia](recover-access.md#the-encryption-key-was-lost-or-changed).

## Locked out

See [Get back into Omnia](recover-access.md).
