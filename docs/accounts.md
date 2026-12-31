# Accounts and sign-in

How to set up a new installation, how people sign in, and what to do on the server when something goes wrong.

Omnia has no passwords and no sign-up. People sign in with a code sent by email, and an account belongs to the whole
installation. A superadmin manages that installation.

The commands below are written as in development. On a server, run the same ones with the application's binary, without
`ddev laravel`.

## Set up a new installation

Until the first superadmin exists, every page leads to `/setup`.

1. Show the setup token:

   ```sh
   ddev laravel setup:token
   ```

2. Open <https://omnia.ddev.site/setup>, or the same path at the [address of your worktree](development.md#worktrees).
3. Enter the token, choose the language of the main site, then give your name and email.

You are signed in, and `/setup` no longer exists. The token works only once. If someone else saw it before you finished,
make a new one with `ddev laravel setup:token --replace`: the previous one stops working.

## Sign in

1. Open the site and enter your email. In development, the code arrives in Mailpit: `ddev mailpit`.
2. Enter the 6 letters and digits in the same browser. Capitals and spaces don't matter.

The page gives the same answer whether the address has an account or not, so that nobody can find out who has one.

| Rule | Value |
| --- | --- |
| A code works for | 10 minutes, once, in the browser that asked for it |
| Tries for a code | 5 |
| Codes for an address | 1 a minute, 5 an hour. A new one cancels the previous one |
| Codes for an IP address | 20 an hour |
| Codes entered from an IP address | 20 a minute |
| Session with "Stay signed in" | 30 days from the sign-in |
| Session without it | Until the browser closes, or 2 hours without activity |

Signing out ends the session of that browser only.

Behind a reverse proxy, list it in `TRUSTED_PROXIES`, in `.env`. Otherwise everyone seems to come from the address of the
proxy, and shares the limits of a single IP address.

## Change the installation settings

A superadmin opens **Administration** in the account menu, then **Installation settings**, to change:

- the name of the main site, which is "Omnia" at first. The tabs of the browser and the sender of the emails show it. The
  logo and the email of `mail:test` stay the same;
- the language of the main site. Its pages and its emails follow it at once.

## Give or take away the superadmin right

The account must exist. The last superadmin can't lose the right.

```sh
ddev laravel superadmin:grant ann@example.com
ddev laravel superadmin:revoke ann@example.com
```

## Sign in when emails don't arrive

This works for superadmins only.

1. In the browser, enter your email and ask for a code.
2. Within 10 minutes, run this command on the server. It replaces the code and shows the new one:

   ```sh
   ddev laravel sign-in:code ann@example.com
   ```

3. Enter that code in the same browser. It works for 10 minutes.
