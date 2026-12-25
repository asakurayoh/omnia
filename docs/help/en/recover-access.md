---
section: installation
order: 4
permission: manage settings
---

# Get back into Omnia

These are the ways back in when nobody can sign in, when Google sign-in broke, when someone lost their email, and the
fixes for a setup token that leaked or an encryption key that was lost. They all need the server’s command line, in
Omnia’s folder.

## Nobody can sign in

The sign-in page says **Sign-in is not configured** when neither email codes nor Google work. Either:

- set up email delivery: see [Set up email delivery](email.md); or
- set up Google sign-in from the server, with `sudo -u omnia ./omnia google:configure`: see
  [Turn on Google sign-in](google.md#from-the-server).

## Google sign-in broke

If Google sign-in fails for everyone (the client was deleted at Google, say) and email delivery works, turn Google off
so users sign in by code:

```sh
sudo -u omnia ./omnia google:disable
```

It asks for confirmation. Then set Google up again with [Turn on Google sign-in](google.md).

## Someone lost their email or Google account

People sign in with their email address, by code or with the Google account of that address. Someone who lost both
ways in (a mailbox closed when they left a company, its Google account deleted with it) can no longer sign in, nor
confirm a new address from their profile. When they are the only administrator, nobody can help them from Omnia
either. Give their account an address they can read:

```sh
sudo -u omnia ./omnia user:email old@example.com new@example.com
```

It names the account and asks for confirmation. Then:

- the account signs in with the new address, by code or with the Google account of that address;
- its Google account is unlinked, it is signed out everywhere, and its AI assistants are disconnected;
- the links already emailed for it stop working, including the **It wasn’t me** links sent to the old address.

Nothing changes when no account uses the first address, when the second isn’t a valid email address, or when an
account already uses it, this one included. The activity log records the change, by **[Console]**. Tell the person to
sign in with the new address.

## The setup token leaked

Before the administrator is created, anyone with the setup token can claim Omnia. If it leaked, replace it:

```sh
sudo -u omnia ./omnia setup:token --regenerate
```

The old token stops working at once. Once the administrator exists, the setup page is gone and the command refuses to
run.

## The encryption key was lost or changed

`APP_KEY` encrypts the sessions and the secrets saved in the settings: the Google client secret, and the setup token
until the administrator exists. When it changes, everyone is signed out and the links already emailed stop working.
If a secret is saved, Omnia can no longer read it:

- before setup, every page leads to the **Diagnostics** page, which says so (see
  [Omnia isn’t ready yet](troubleshooting.md#omnia-isnt-ready-yet));
- after setup, every page shows a server error, and the [server logs](troubleshooting.md#server-logs) name the column,
  like “error occurred while decoding column google_client_secret”.

1. If you still have the old key, put it back in `APP_KEY` and restart Omnia. Nothing else is needed.
2. Otherwise, erase the Google client, whose secret Omnia can no longer read:

   ```sh
   sudo -u omnia ./omnia google:disable --force
   ```

   If Google sign-in wasn’t set up, it says so and changes nothing.

3. If the administrator doesn’t exist yet, replace the setup token too:

   ```sh
   sudo -u omnia ./omnia setup:token --regenerate
   ```

   It shows the new token, for the setup page. Until you run it, every page keeps leading to the **Diagnostics** page.
   Without `--regenerate`, `setup:token` refuses to show a token it can’t read.

Omnia works again, without Google sign-in: set it up again with [Turn on Google sign-in](google.md). Until then, users
sign in with an email code, if email delivery is set up; otherwise, see [Nobody can sign in](#nobody-can-sign-in).

To change the key on purpose, move the old one to `APP_PREVIOUS_KEYS` when you set the new one: what it encrypted
stays readable. See the [Server reference](server-reference.md#environment-variables).
