---
section: installation
order: 6
permission: manage settings
---

# Troubleshooting

Solutions to the problems an administrator may meet on an Omnia server. For problems signing in as a user, see
[Sign in](sign-in.md#when-it-doesnt-work).

## The sign-in page doesn't offer a code

Omnia offers codes only when it can send emails: `MAIL_MAILER` must be `resend`. See
[Set up email delivery](email.md).

## Codes or confirmation links never arrive

1. Check that the queue worker runs (`./omnia queue:work`): it sends every email.
2. Check the sender: `MAIL_FROM_ADDRESS` must be in a domain verified at Resend, and `RESEND_API_KEY` valid.
3. Look at the queue worker's output for errors from Resend.
4. Check that the person's address is the one of their Omnia account: Omnia doesn't send codes to unknown addresses,
   and doesn't say so.

## Google says “redirect_uri_mismatch”

The OAuth client at Google doesn't have Omnia's redirect URI. Copy it from **Settings** > **Google sign-in** >
**Configure**, and add it under **Authorized redirect URIs** in the Google Cloud console. Check that `APP_URL` is
Omnia's real public address: the URI is built from it.

## “No account uses this Google address”

Omnia only signs in existing accounts. The person's Google account must have the email address of their Omnia account.

## Everyone hits “Too many attempts”

Omnia limits sign-in attempts per visitor's network address. Behind a reverse proxy without `TRUSTED_PROXIES`, every
visitor seems to come from the proxy and shares one limit. Set `TRUSTED_PROXIES` to the proxy's address. See the
[Server reference](server-reference.md#environment-variables).

## Links in emails point to the wrong address

The links are built from `APP_URL`: set it to Omnia's public address, with `https://`, and restart Omnia.

## Every page shows a server error

If the error log names a column, like “error occurred while decoding column google_client_secret”, `APP_KEY` changed.
See [Get back into Omnia](recover-access.md#the-encryption-key-was-lost-or-changed).

## Locked out

See [Get back into Omnia](recover-access.md).
