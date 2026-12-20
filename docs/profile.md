# Profile

Every signed-in user edits their own name and email at `/profile`, from the avatar menu. The name changes at once. A
new email only replaces the old one once a link sent to the new address is used; the user then signs in again with it,
with Google or a [one-time code](authentication.md#one-time-codes). The old address gets a warning with an
**It wasn't me** link that puts it back, for a week.

## Routes

| Route | Handler | Who |
| --- | --- | --- |
| `GET /profile` | `profile::edit` | signed-in users |
| `PUT /profile` | `profile::update` | signed-in users |
| `DELETE /profile/pending-email` | `pending_emails::destroy` | signed-in users |
| `GET`, `POST /email-confirmations/{user}/{token}` | `email_confirmations::create`, `::store` | anyone with the signed link |
| `GET`, `POST /email-reversions/{user}/{reversion}/{token}` | `email_reversions::create`, `::store` | anyone with the signed link |

The link routes sit outside both the guest and the signed-in groups, so a link works signed in or not, on any device.
Like the code routes, they answer `404` when emails don't reach people (`require_mail_delivery`); the profile page then
shows the email as read-only.

## Asking for a new email

The logic lives in `src/actions/email_changes.rs`; the handlers only call it.

`PUT /profile` takes the name and the email, lowercased. An email that another user has is refused
(`errors.email_taken`): only signed-in users see this, and there is no self sign-up. When the email differs from the
current one, `email_changes::request`:

- keeps the **pending change** in the cache for 60 minutes: the new address and a bcrypt hash of a random
  40-character token. A user has one pending change at most; a new request replaces it, which voids the previous link;
- adds a **reversion** to the user's list: the current address and the hash of another token. Reversions older than
  7 days are dropped;
- queues `ConfirmEmailChange` to the **new** address, with a temporary signed URL to
  `/email-confirmations/{user}/{token}` that expires with the pending change;
- queues `EmailChangeRequested` to the **old** address, for the user's security. It names the new address, says to
  ignore it if the user asked, and otherwise to use the **It wasn't me** link: a temporary signed URL to
  `/email-reversions/{user}/{reversion}/{token}`, valid 7 days, even once the change is confirmed.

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
   - ends every session of the user: their rows in the `sessions` table and their "remember me" token. This browser
     is signed out too if it was theirs; another user signed in on it stays signed in. Sessions on other devices only
     end with the `database` session driver (`SESSION_DRIVER`), the default: other drivers keep no rows to delete.

   It then redirects to `/login?email=<address>` with the `profile.email_changed` or `profile.email_reverted` status.

Confirming drops the pending change. Reverting puts back the address the request changed from, drops the pending
change, and drops that reversion and every newer one. Older reversions stay: someone who took over a session and
changed the email twice gets a warning link at their own address for the second change, and using it can't void the
link the owner received for the first.

Each step checks the signature, the token, and that no other user has the address. A lock per user
(`email-change-lock:{user}`) keeps requests, cancellations, confirmations and reversions from interleaving, so each
link works once. Under the lock, a request also checks that the user hasn't changed since it signed them in
(`updated_at`): one already under way when a reversion ended the sessions is refused (`errors.account_changed`), and
sends nothing. An address another user took at the last moment is caught by the unique index and treated as taken.
The page explains a failed link instead of showing a bare `403`: `problem: "invalid"` for a link tampered with,
expired, cancelled, replaced or already used, and `problem: "taken"` when another user has the address.

## Limits

- **Whoever controls an old address can take the account back for 7 days.** The warning link works even after the
  change is confirmed, and the oldest one wins. Someone who leaves a work address for a personal one, or leaves an
  address because it was compromised, stays exposed to whoever still reads it until the link expires.
- **Pending changes and reversions live in the cache.** Clearing it (`cache:clear`, or the dev toolbar's reset) voids
  every confirmation and warning link at once.
