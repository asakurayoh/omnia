# Accounts and sign-in

How to set up a new installation, how people sign in and change their profile, and what to do on the server when
something goes wrong.

Omnia has no passwords and no sign-up. People sign in with a code sent by email, and an account belongs to the whole
installation, which a superadmin manages. After the [setup](#set-up-a-new-installation), someone new gets an account by
accepting an [invitation to a space](spaces.md#invite-people).

The commands below are written as in development. On a server, run the same ones with the application's binary, without
`ddev laravel`.

## Set up a new installation

Until the first superadmin exists, every page leads to `/setup`.

1. Show the setup token:

   ```sh
   ddev laravel setup:token
   ```

   In development, the [developer toolbar](developer-toolbar.md) shows it too.

2. Open <https://omnia.ddev.site/setup>, or the same path at the [address of your worktree](development.md#worktrees).
3. Enter the token, choose the language of the main site, then give your name and email.

You are signed in, and `/setup` no longer exists. The token works only once. If someone else saw it before you finished,
make a new one with `ddev laravel setup:token --replace`: the previous one stops working.

## Sign in

1. Open the site and enter your email. In development, the code arrives in Mailpit: `ddev mailpit`.
2. Enter the 6 letters and digits in the same browser. Capitals and spaces don't matter.

You then arrive at the page that you asked for, at the invitation that you opened, or [at your
space](spaces.md#reach-a-space).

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

Signing out ends the session of that browser only. To end the others, see
[Sign out of the other devices](#sign-out-of-the-other-devices).

Behind a reverse proxy, list it in `TRUSTED_PROXIES`, in `.env`. Otherwise everyone seems to come from the address of the
proxy, and shares the limits of a single IP address.

## Change a profile

"My profile", in the account menu, is at `/profile`, or `/profil` in French. A new name applies at once, in every space.

### Change the email

1. The person enters the new address. It gets a link to confirm, and the current address is told about the request.
2. The link opens a page that asks to confirm. Until then, the current address stays the one that signs in, and the
   person can cancel the request from their profile.
3. Once confirmed, the new address signs in. The old one gets a link that undoes the change.

Undoing gives the old address back, even after other changes since then, and signs the account out everywhere. The
address that it replaces is told by email, without a link.

So that a thief can't use these links to keep an account, an older address always has the last word:

- Each new change gives the links that still work 3 days again, from that change.
- When a later change is undone, every older address that could still undo gets a new link, for 3 days. It replaces its
  previous one.
- Asking to go back to an address whose change can still be undone does the same as its link, once confirmed.

| Rule | Value |
| --- | --- |
| The link to confirm works for | 24 hours, once. A new request replaces it |
| The link to undo works for | 3 days, once. Later changes extend it |
| The old address is reserved for | As long as that link works: no other account can take it |
| Requests for an account | 5 an hour |

Both links work without signing in, from any browser. Opening one changes nothing by itself, because some email programs
open links to check them.

Both links show the name of the account, so that nobody confirms an address for someone else's by mistake.

When the new address already has an account, or is reserved, the profile page answers as usual. That address then gets an
email that says so, instead of the link, so that nobody can find out who has an account.

The links sent by email start with `APP_URL`, in `.env`: set it to the public address of the site.

### Sign out of the other devices

The profile lists the browsers used in the last 2 hours. The button under the list signs out every other browser,
including those with "Stay signed in" that the list doesn't show. It also cancels a change of address that waits, in
case someone else asked for it. This browser stays signed in, and if it had "Stay signed in", its 30 days start over.

## Change the installation settings

A superadmin opens **Administration** in the account menu, then **Installation settings**, to change:

- the name of the main site, which is "Omnia" at first. The tabs of the browser and the sender of the emails show it. The
  logo and the email of `mail:test` stay the same;
- the language of the main site. Its pages and its emails follow it at once.

## Give or take away the superadmin right

The account must exist. The last superadmin can't lose the right. Losing it also ends their [visit of a
space](spaces.md#visit-a-space), and the [requests about managers](spaces.md#remove-a-manager) that they made during a
visit.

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
