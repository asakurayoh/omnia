---
section: installation
order: 4
permission: manage settings
---

# Get back into Omnia

These are the ways back in when sign-in fails for an administrator. They all need the server's command line, in
Omnia's folder.

## Nobody can sign in

The sign-in page says **Sign-in is not configured** when neither email codes nor Google work. Either:

- set up email delivery: see [Set up email delivery](email.md); or
- set up Google sign-in from the server:

  ```sh
  ./omnia google:configure
  ```

  It shows how to create the OAuth client at Google (see [Turn on Google sign-in](google.md)), then asks for the client
  ID, the secret and an optional Google Workspace domain. It checks them with Google and saves them.

## Google sign-in broke

If Google sign-in fails for everyone (the client was deleted at Google, say) and email delivery works, turn Google off
so people sign in by code:

```sh
./omnia google:disable
```

It asks for confirmation. Then set Google up again with [Turn on Google sign-in](google.md).

## The setup token leaked

Before the administrator is created, anyone with the setup token can claim Omnia. If it leaked, replace it:

```sh
./omnia setup:token --regenerate
```

The old token stops working at once. Once the administrator exists, the setup page is gone and the command refuses to
run.

## The encryption key was lost or changed

`APP_KEY` encrypts the sessions and the secrets saved in the settings: the Google client secret, and the setup token
until the administrator exists. When it changes, everyone is signed out and the links already emailed stop working.
If a Google client secret is saved, Omnia can no longer read it: every page shows a server error, and the commands
fail with “error occurred while decoding column google_client_secret”.

1. If you still have the old key, put it back in `APP_KEY` and restart Omnia. Nothing else is needed.
2. Otherwise, erase the unreadable secrets in the database, for instance with `psql`:

   ```sql
   UPDATE settings
   SET google_client_id = NULL, google_client_secret = NULL, google_domain = NULL, setup_token = NULL;
   ```

   Omnia works again, without Google sign-in. Set it up again with [Turn on Google sign-in](google.md), and, if the
   administrator doesn't exist yet, get a new setup token with `./omnia setup:token`.

To change the key on purpose, move the old one to `APP_PREVIOUS_KEYS` when you set the new one: what it encrypted
stays readable. See the [Server reference](server-reference.md#environment-variables).
