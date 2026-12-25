# Application settings

Application-wide settings live in a single row of the `settings` table (`app::models::Setting`), read with
`Setting::current()`. They are kept in the database rather than in `.env`, so they survive deployments and an
administrator can change them without access to the server. Secrets are encrypted with `APP_KEY` (`Encrypted<String>`
columns): keep `APP_KEY` stable across deployments. A saved secret that no key in `APP_KEY` or `APP_PREVIOUS_KEYS`
decrypts makes `Setting::current()` fail, so every page and every command that loads the settings fails too, until the
old key is back or `google:disable` and `setup:token --regenerate` erase or replace the secret (see
[Get back into Omnia](help/en/recover-access.md#the-encryption-key-was-lost-or-changed)).

| Column | What |
| --- | --- |
| `locale` | The application language, `en` or `fr` (see [localization](localization.md)) |
| `setup_token` | Encrypted. The [setup](setup.md) token, deleted once setup is complete |
| `google_client_id` | The Google OAuth client ID; Google sign-in is off without it |
| `google_client_secret` | Encrypted. The Google OAuth client secret |
| `google_domain` | Optional. Only accounts of this Google Workspace domain may sign in with Google |
| `assistants_enabled` | Whether users can connect [AI assistants](mcp.md). `false` by default |

Changes to the language, to the Google client and to the assistants are recorded in the [activity log](activity-log.md),
without the secret.

Code that must work whatever the key never loads the row: `Setting::saved()` reads it without decrypting anything,
`Setting::lock_saved()` does the same and locks it until the transaction ends, and `Setting::row()` is the query to
write it. `google:disable` and `setup:token --regenerate` use them.

Email delivery is not a setting: it comes from the server's environment (`MAIL_*` and `RESEND_API_KEY`, see
[Set up email delivery](help/en/email.md)).

## The settings page

`/settings` is for users with the `manage settings` [permission](permissions.md) (`SettingPolicy::update`); others get a
`403`.

The page is a single card with one row per setting: the label and its description on the left, the control on the
right. When the card is narrower than 28rem (on a phone), the control moves below the label.

- **Language** (`PUT /settings/general`, `general_settings::update`): the application language, an English | Français
  toggle. Picking the other language saves it right away, without a toast: the whole interface switching language is
  the confirmation. The toggle moves at once, before the server answers; picking again interrupts the previous
  request, and a failure puts the saved language back with an error toast. `actions::language::change` saves it, and
  computes again the [stored titles](entities.md#the-title) that show a [date](item-types.md#precision-of-a-date).
- **Google sign-in**: a badge next to the label says whether it is **Enabled** (a client ID and a secret are saved) or
  **Not configured**. On the right are **Configure** and, once something is saved, **Disable**.
  - **Configure** (`PUT /settings/google`, `google_settings::update`) opens a dialog that takes the client ID, client
    secret and optional Workspace domain. **Save** and **Cancel** sit at its bottom left, stacked at full width on a
    phone ([dialog buttons](design.md#buttons-of-an-edit-dialog)). On a short screen, only the form scrolls: the
    dialog's title stays in view.
  - **How do I get these credentials?**, under the **Client credentials** description, opens **Create the OAuth
    client** over the form, which keeps what was typed ([a dialog opened from another
    one](design.md#dialogs)). It lists the six steps in the Google Cloud console, with **Open the Google Cloud
    console** in the first and, in the fifth, the redirect URI to register (`Setting::google_callback_url()`, from
    `APP_URL`) with a **Copy** button. **Done**, Escape and its close button go back to the form.
  - The dialog always opens on the saved values: **Cancel** closes it and drops what was typed. The secret is never
    sent back to the page, so its field opens empty; leaving it empty keeps the saved one. **Save** stays disabled
    until a field changes.
  - Emptying the client ID turns Google sign-in off. A secret or a domain sent with an empty client ID is refused
    instead, with `errors.required` under the client ID, and nothing changes. Since the dialog opens on the saved
    domain, turning Google off from it means emptying the domain too; **Disable** does it in one click.
  - Before saving, the values are checked (see [checking the Google credentials](#checking-the-google-credentials)).
    When a check fails, the dialog stays open with the error under its field, the **Save** button shakes once its
    spinner is gone, and nothing is saved. Otherwise, the dialog closes with a `settings.google_saved` toast.
  - **Disable** (`DELETE /settings/google`, `google_settings::destroy`) erases the client ID, secret and domain after a
    confirmation dialog. The dialog warns that without working email nobody can sign in afterwards. It ends with a
    `settings.google_turned_off` toast, and the badge turns back to **Not configured**.
- **Assistants** (`PUT /settings/assistants`, `assistant_settings::update`): whether users can connect [AI
  assistants](mcp.md), **Enabled** or **Disabled** on the badge. **Enable** saves at once; **Disable** asks first, since
  it locks out every connected assistant. The connections are kept. Both end with a toast.

## Checking the Google credentials

The settings page and `google:configure` both save through `google_credentials::configure`
(`src/actions/google_credentials.rs`), which saves nothing unless every check passes. It returns a `Rejected` that
names the field and the translation key of the error; the page shows it under that field and the command prints it in
English.

1. An empty client ID turns Google sign-in off and forgets the secret and domain, with no other check.
2. A client ID needs a secret: the one given, or else the saved one (`errors.required` on `client_secret`).
3. The domain, when given, must be a bare domain like `example.com` (`errors.domain_invalid` on `domain`).
4. The client ID must end with `.apps.googleusercontent.com` (`errors.google_client_id_format` on `client_id`).
5. Google must accept the client, as described below.

Google has no endpoint to validate a client, so `configure` exchanges a made-up authorization code: a
form `POST` to `https://oauth2.googleapis.com/token` with the client ID, the secret (the saved one when the field is
left empty), `grant_type=authorization_code` and the redirect URI, with a 10-second timeout. Google checks the client
before the code, so its error tells which part is wrong:

| Google's `error` | Meaning | Result |
| --- | --- | --- |
| `invalid_grant` | The client is fine; only the made-up code is refused | Saved |
| `redirect_uri_mismatch` | The client is fine, but the redirect URI isn't registered in it | Saved, with a warning in the log |
| `invalid_client` or `unauthorized_client`, described as "not found" | No client has this ID | `errors.google_client_unknown` on `client_id` |
| `invalid_client` or `unauthorized_client`, otherwise | The secret is wrong | `errors.google_secret_wrong` on `client_secret` |
| Anything else, no JSON, or no answer (connection failure, timeout) | The client couldn't be checked | `errors.google_unreachable` on `client_id` |

A missing redirect URI doesn't stop the save: it can be added in the Google Cloud console without entering the
credentials again, and the logged warning names the URI to add.

Only the unknown client answer has been confirmed against Google itself. The other rows, and the order in which Google
checks the client, the redirect URI and the code, are what its OAuth error codes imply; if saving a real client fails
unexpectedly, check this table first.

Asking Google takes up to 10 seconds, during which the settings aren't locked: another administrator can change them.
`configure` then locks the row and reads it again before it saves:

- When the form left the secret empty and the saved one was erased or replaced in the meantime, nothing is saved, and
  `errors.required` shows under `client_secret`: Google never checked the new ID with that secret. Entering the secret
  and saving again works.
- A save that comes with its own secret goes through, whatever changed.

Tests fake Google with `client::fake()` (see `tests/admin_settings.rs`): a `400` with `{"error": "invalid_grant"}`
lets credentials through. A bare `client::fake()` answers an empty `200`, which counts as an unexpected answer.

## From the command line

`google:configure` sets up Google sign-in on a server where nobody can sign in yet (no Google client and no working
email). It prints the steps to create the OAuth client, with the redirect URI, then asks for the client ID, the secret
(hidden) and the optional domain:

```sh
ddev laravel google:configure
ddev laravel google:configure --client-id=… --client-secret=… --domain=example.com   # without prompts
```

It runs the same [checks](#checking-the-google-credentials) as the settings page, but always needs both a client ID
and a secret: it sets up a client, so an empty secret is refused even when one is saved, and an empty client ID points
to `google:disable` instead of turning Google off. When a check fails, it prints the reason and "Nothing was saved.",
then exits with status `1`.

`google:disable` does the same as **Disable** on the settings page: it erases the client ID, secret and domain, without
asking Google. It shows the same warning and asks for confirmation (default no; declining exits with status `1`), unless
`--force` is given. When nothing is saved, it says Google sign-in is already off and exits with status `0`.

```sh
ddev laravel google:disable
ddev laravel google:disable --force   # without confirmation, for scripts
```

The command and the **Disable** button both call `google_credentials::forget`, which never decrypts the secret, and
the activity log gets the entry the `Setting` model would write. Only the command can erase a secret that no key
decrypts anymore: every page loads the settings, so the button is out of reach until then.

`forget` locks the settings row before it reads what it erases, in the same transaction. Without the lock, a client
saved between the read and the write would be erased, but the entry would show the one before it. When Google is turned
off twice at the same time, the second waits for the first, finds nothing left to erase and adds no entry. `configure`
[locks the same row](#checking-the-google-credentials) to save, so a save and a removal wait for each other.
