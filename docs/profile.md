# Profile

Every signed-in user edits their own name and email at `/profile`, from the avatar menu. The name changes at once. A
new email only replaces the old one once a link sent to the new address is used, and the user then signs in again with
it, with Google or a [one-time code](authentication.md#one-time-codes).

## Routes

| Route | Handler | Who |
| --- | --- | --- |
| `GET /profile` | `profile::edit` | signed-in users |
| `PUT /profile` | `profile::update` | signed-in users |
| `DELETE /profile/pending-email` | `pending_emails::destroy` | signed-in users |
| `GET`, `POST /email-confirmations/{user}/{token}` | `email_confirmations::create`, `::store` | anyone with the signed link, signed in or not |

The confirmation routes sit outside both the guest and the signed-in groups, so the link works on any device and in
any browser. Like the code routes, they answer `404` when emails don't reach people (`require_mail_delivery`). The
profile page then shows the email as read-only, since no link could confirm a new address.

## Changing the email

The logic lives in `src/actions/email_changes.rs`; the handlers only call it.

1. `PUT /profile` takes the name and the email, lowercased. An email that another user has is refused
   (`errors.email_taken`): only signed-in users see this, and there is no self sign-up. When the email differs from
   the current one, `email_changes::request`:
   - keeps the pending change in the cache for 60 minutes: the new address and a bcrypt hash of a random 40-character
     token. A user has one pending change at most, and a new request replaces it, which voids the previous link;
   - queues `ConfirmEmailChange` to the **new** address, with a temporary signed URL to
     `/email-confirmations/{user}/{token}` that expires with the pending change;
   - queues `EmailChangeRequested` to the **old** address, for the user's security: it names the new address, says to
     ignore it if the user asked, and to cancel the change from the profile otherwise.

   The toast says where the link went (`profile.confirmation_sent`), and the profile page shows the pending change,
   with a button to cancel it (`DELETE /profile/pending-email`).
2. `GET /email-confirmations/...` (`email_confirmations::create`) only shows the name of the account, the new address
   and a **Confirm** button (`Auth/ConfirmEmail`). The name keeps someone from confirming for an account that isn't
   theirs. Opening the link changes nothing, because mail scanners such as Outlook Safe Links open the
   links of the emails they check.
3. `POST` to the same signed URL (`email_confirmations::store`) applies the change:
   - sets the email, and `email_verified_at` to now, since the link proves the address;
   - unlinks Google (`provider` and `provider_id`), which was linked to the old address. The next Google sign-in links
     the account whose verified address is the new one (see [Google](authentication.md#google));
   - ends every session of the user: their rows in the `sessions` table, their "remember me" token, and this
     browser's session if it is theirs. Sessions are only ended everywhere with the `database` session driver
     (`SESSION_DRIVER`), the default: other drivers keep no rows to delete;
   - redirects to `/login?email=<new address>` with the `profile.email_changed` status.

Both steps check the signature, the token against the pending change, and that no other user took the address in the
meantime. The `POST` takes the pending change out of the cache, so a link works once, even with two simultaneous
submits, or a newer request at the same moment. The change and the end of the sessions happen in one transaction. A
link that is tampered with, expired, cancelled, replaced or already used shows `problem: "invalid"`, and an
address taken since shows `problem: "taken"`: the page explains it instead of a bare `403`.

Requests are limited to 5 an hour per user (`errors.too_many_attempts`), since each one emails an address of their
choosing. Both emails are queued in the application's language, like the codes.
