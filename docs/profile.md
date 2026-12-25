# Profile

Every signed-in user edits their own name, email and [picture](#the-picture) at `/profile`, and chooses their
[theme](#the-theme) in the account menu. The name changes at once. A new email only replaces the old one once a link
sent to the new address is used; the user then signs in again with it, with Google or a [one-time
code](authentication.md#one-time-codes). The old address gets a warning with an **It wasn't me** link that puts it back,
for 3 days. When the owner lost their inbox or Google account, the server's [`user:email`](#from-the-command-line)
command changes the address instead. Changes of name, picture and theme, and each step of an email change, are in the
[activity log](activity-log.md).

## Routes

| Route | Handler | Who |
| --- | --- | --- |
| `GET /profile` | `profile::edit` | signed-in users |
| `PUT /profile` | `profile::update` | signed-in users |
| `DELETE /profile/pending-email` | `pending_emails::destroy` | signed-in users |
| `PUT /profile/picture` | `profile_pictures::update` | signed-in users |
| `GET /profile/images/{image}/{width}` | `profile_images::show` | signed-in users, their own image only |
| `GET /profile/gravatar` | `profile_gravatars::show` | signed-in users, their own only |
| `PUT /profile/theme` | `profile_themes::update` | signed-in users |
| `GET`, `POST /email-confirmations/{email_change}/{token}` | `email_confirmations::create`, `::store` | anyone with the signed link |
| `GET`, `POST /email-reversions/{email_change}/{token}` | `email_reversions::create`, `::store` | anyone with the signed link |

The link routes sit outside both the guest and the signed-in groups, so a link works signed in or not, on any device.
Like the code routes, they answer `404` when emails don't reach people (`require_mail_delivery`); the profile page then
shows the email as read-only.

## Asking for a new email

The logic lives in `src/actions/email_changes.rs`; the handlers only call it.

`PUT /profile` takes the name and the email, lowercased. An email that another user has is refused
(`errors.email_taken`): only signed-in users see this, and there is no self sign-up. When the email differs from the
current one, `email_changes::request`:

- records the request in the `email_changes` table (`EmailChange`): the old and the new address, and a bcrypt hash of
  each link's random 40-character token. Emptying a hash voids its link;
- voids the confirmation link of the user's earlier requests: a user has one **pending change** at most, the latest;
- queues `ConfirmEmailChange` to the **new** address, with a temporary signed URL to
  `/email-confirmations/{email_change}/{token}`, valid 60 minutes;
- queues `EmailChangeRequested` to the **old** address, for the user's security. It names the new address, says to
  ignore it if the user asked, and otherwise to use the **It wasn't me** link: a temporary signed URL to
  `/email-reversions/{email_change}/{token}`, valid 3 days, even once the change is confirmed.

Being in a table, not the cache, the links survive `cache:clear`. Only the request limit below lives in the cache. A
[scheduled task](help/en/server-reference.md#processes) runs `email_changes::prune` daily at midnight UTC: it deletes
the requests older than 3 days, whose links have all expired, with the addresses they hold.

Requests are limited to 5 an hour per user (`errors.too_many_attempts`), since each one emails an address of their
choosing. Both emails are queued in the application's language, like the codes.

The toast says where the link went (`profile.confirmation_sent`). The profile page shows the pending change, with a
button to cancel it (`DELETE /profile/pending-email`).

## Using a link

Both links work the same way, on one page (`Auth/EmailLink`, with `purpose` set to `confirm` or `revert`):

1. `GET` shows the name of the account, the address the link sets and a button. Opening the link changes nothing,
   because mail scanners such as Outlook Safe Links open the links of the emails they check; the account name keeps
   someone from using a link for an account that isn't theirs.
2. `POST` to the same signed URL applies it, in one transaction:
   - sets the email, and `email_verified_at` to now, since the link proves the address;
   - unlinks Google (`provider` and `provider_id`), which may belong to whoever controlled the other address. The next
     Google sign-in links the account whose verified address is the new one (see [Google](authentication.md#google));
   - ends every session of the user, with a [new password hash](#how-the-sessions-end). This browser is signed out too
     if it was theirs; another user signed in on it stays signed in;
   - disconnects the user's [AI assistants](mcp.md#when-the-access-ends), and those about to be.

   It then redirects to `/login?email=<address>` with the `profile.email_changed` or `profile.email_reverted` status.

Confirming voids its link. Reverting puts back the address the request changed from, voids the pending change, and voids
that warning link and the newer ones, in the order of the user's requests (`sequence`, numbered under the lock below,
unlike creation times, which two requests can share). Older ones stay: someone who took over a session and changed the
email twice gets a warning link at their own address for the second change, and using it can't void the link the owner
received for the first.

Each step checks the signature, the token and its age, and that no other user has the address. Requests, cancellations
and the use of links run in a transaction that locks the user's row (`lock_for_update`), so they never interleave and
each link works once. Under the lock, a request also checks that the user hasn't changed since it signed them in
(`updated_at`): one already under way when a reversion ended the sessions is refused (`errors.account_changed`), and
sends nothing. An address another user took at the last moment is caught by the unique index and treated as taken. The
page explains a failed link instead of showing a bare `403`: `problem: "invalid"` for a link tampered with, expired,
cancelled, replaced or already used, and `problem: "taken"` when another user has the address.

### How the sessions end

Nobody has a password, but the framework signs a fingerprint of `users.password` into each session and "remember me"
cookie, and compares it with the database on every request. `apply`, in `src/actions/email_changes.rs`, which the links
and `user:email` share, sets that column to the hash of a random text kept nowhere. Every session and cookie from before
is then refused at its next request, with any session driver (`SESSION_DRIVER`).

That includes a sign-in under way during the change: it read the user before, so the session it saves afterwards holds
the former fingerprint. Deleting the user's rows in `sessions` and emptying their "remember me" token, which `apply`
also does, would miss it.

- The hash is made before the transaction, because hashing is slow on purpose and would hold the lock on the user's row.
- `email_confirmations::store` and `email_reversions::store` read who is signed in before the change: afterwards, the
  browser's own session is refused too, and they couldn't tell whether to clear Inertia's history.

## The picture

The button of the account menu shows what the user chose. Three columns of `users` hold it:

| Column | What |
| --- | --- |
| `picture` | The `Picture` enum, next to `User`: `icon`, the default, `gravatar` or `image` |
| `image` | Their own image, as an item has one (see [Images](images.md)) |
| `image_crop` | The visible area of the image, an `ImageCrop`: `x`, `y` and `size`, the square around the frame, in pixels of the original once upright |

`HandleInertiaRequests` shares them in `auth.user`, with the address of the Gravatar. `UserAvatar`
(`resources/js/components/user-avatar.tsx`) draws them, in the header and in the preview of the profile. The user icon
shows while a picture loads, and when it can't.

`PUT /profile/picture` takes `picture`, `image` or `remove_image` as [the forms of items](images.md#saving) do, and
`image_crop`. `actions::profile_pictures::update` locks the user's row and writes the three columns in one transaction:

- **The image and its area come and go together.** A new image needs an area (`errors.invalid` on `image_crop`), and
  removing the image empties both.
- **The area stays within the image,** and is at least a third of its shorter side: the reduced images that show it are
  384 px wide at most, so a smaller one would look blurred. Anything else is refused with `errors.invalid`.
- **`image` needs an image:** without one, or when it's removed, the answer is `errors.image_required`.
- **Another choice keeps the image,** with its area, so that the user can come back to it.

The form (`PictureCard`, in `resources/js/components/profile/picture-card.tsx`) sends a new file or a moved area only
while **My image** is selected, but a removal always.

No file is made for the visible area. `placeOf` (`resources/js/lib/image-area.ts`) places a reduced image behind the
frame with CSS, so changing the area is instant.

### Gravatar

`actions::gravatar` asks gravatar.com for the picture, and `GET /profile/gravatar` passes it on, so the browser never
contacts Gravatar:

- **What Gravatar gets:** the SHA-256 hash of the trimmed, lowercase email address, from the server. It gets neither the
  user's network address nor their browser's details, and the request doesn't name Omnia.
- **When:** once the user selects **Gravatar** on their profile, before saving, since the preview shows it. Nothing
  shows its address for a user who never selects it, so nothing is asked.
- **What is passed on:** a JPEG, a PNG or a WebP, by its content, of 1 MB at most, within 5 seconds.
  `support::downloads::get` downloads it, from public addresses only. No picture (`d=404`), another type or any failure
  is a `404`, which gives the user icon.
- **How long it's kept:** a day in the browser, or 5 minutes for a missing one; never on the server. The address has a
  version, `?v=`, from the hash of the email, so a new email never shows the old picture.

## The theme

Each user's light or dark theme is the `theme` column of `users` (the `Theme` enum next to `User`: `system`, the
default, `light` or `dark`), so it follows them on every device. `HandleInertiaRequests` shares it as
`auth.user.theme`, and the account menu's **Theme** row changes it with `PUT /profile/theme`. The route takes no user:
it only changes the signed-in user's theme, refuses any other value with `errors.invalid`, and answers
`Redirect::back()` without a toast, so the menu stays open on the same page. The change is a `users` / `updated`
entry in the activity log.

The theme shows from the first paint, without a white flash. The root view, `resources/views/app.html`, puts the
signed-in user's theme on `<html>` as `data-theme`, and its inline script, which runs before the stylesheets, puts the
`dark` class on `<html>` from, in this order:

1. `data-theme`, whenever someone is signed in: `light` or `dark`, or the device's preference for `system`. A signed-in
   user's theme, even `system`, always wins over `omnia.theme`;
2. `omnia.theme` in local storage, which only the [dev toolbar](dev-toolbar.md) writes, and only signed out;
3. the device's preference (`prefers-color-scheme`).

Its listener reads the same order whenever the device switches, so a device switch never overrides **Light** or
**Dark**. Signing in, signing out and saving the theme are Inertia visits, which don't run that script again: the
layout around every page, `DevToolbarLayout`, calls `applyTheme` (`resources/js/lib/theme.ts`) whenever
`auth.user.theme` changes, which updates `data-theme` and the class. `shownTheme`, in the same module, makes the
script's choice. Saving the theme updates `auth.user.theme` at once, as an optimistic update, so the page and the
radio items change before the server answers, and take the old theme back if it refuses.

The user's theme is never written to local storage: signed out, Omnia follows the device, so signing out may turn
the page from dark to light.

## From the command line

When the owner of an account lost their inbox and can't sign in with Google either, no link can reach them:
`user:email` gives the account another address at once, from the server. It is the way back in for a sole
administrator, since nobody else can help them in the application.

```sh
ddev laravel user:email ada@example.com lovelace@example.com
ddev laravel user:email ada@example.com lovelace@example.com --force   # without confirmation, for scripts
```

It lowercases both addresses, then refuses, with "Nothing was changed." and status `1`, when no user has the current
address, the new one is not a valid email, or another user has it. Otherwise it names the account and asks for
confirmation (default no; declining exits with status `1`), unless `--force` is given. When the account already has the
new address, it says so and exits with status `0`.

`email_changes::replace` then does what a confirmation link does, under the same lock (see [Using a
link](#using-a-link)): it sets the email and `email_verified_at`, unlinks Google, [ends every
session](#how-the-sessions-end) of the user and disconnects their AI assistants. It also voids all their links, the **It
wasn't me** ones included, since the lost inbox may hold one. Without the Google unlinking, the lost Google account
would still sign in: Google sign-in matches the linked account before the email. Codes already sent to the old address
stop working by themselves, since no user has that address anymore.

The `email_replaced` entry in the activity log is by **[Console]**, not by the user, who proved nothing.

## Limits

- **Whoever controls an old address can take the account back for 3 days.** The warning link works even after the
  change is confirmed, and the oldest one wins. Someone who leaves a work address for a personal one, or leaves an
  address because it was compromised, stays exposed to whoever still reads it until the link expires.
