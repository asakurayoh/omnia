# Application settings

Application-wide settings live in a single row of the `settings` table (`app::models::Setting`), read with
`Setting::current()`. They are kept in the database rather than in `.env`, so they survive deployments and an
administrator can change them without access to the server. Secrets are encrypted with `APP_KEY` (`Encrypted<String>`
columns): keep `APP_KEY` stable across deployments, or the saved secrets become unreadable and must be entered again.

| Column | What |
| --- | --- |
| `locale` | The application language, `en` or `fr` (see [localization](localization.md)) |
| `setup_token` | Encrypted. The [setup](setup.md) token, deleted once setup is complete |
| `google_client_id` | The Google OAuth client ID; Google sign-in is off without it |
| `google_client_secret` | Encrypted. The Google OAuth client secret |
| `google_domain` | Optional. Only accounts of this Google Workspace domain may sign in with Google |

Email delivery is not a setting: it comes from the server's environment (`MAIL_*` and `RESEND_API_KEY`, see
[deployment](deployment.md#environment)).

## The settings page

`/settings` is for administrators only (`SettingPolicy::update`, which checks `users.is_admin`); others get a `403`.

- **General** (`PUT /settings/general`, `general_settings::update`): the application language, an English | Français
  toggle. Picking the other language saves it right away, without a toast: the whole interface switching language is
  the confirmation. The toggle moves at once, before the server answers; picking again cancels the previous save,
  and a failure puts the saved language back with an error toast.
- **Google sign-in** (`PUT /settings/google`, `google_settings::update`): shows the redirect URI to register in the
  Google Cloud console (`Setting::google_callback_url()`, from `APP_URL`), then takes the client ID, client secret and
  optional Workspace domain.
  - The secret is never sent back to the page: its field empties once saved, and leaving it empty keeps the saved one.
  - A first client ID needs a secret.
  - Emptying the client ID turns Google sign-in off and forgets the secret and domain.
  - The domain must be a bare domain, like `example.com`.
  - Once something is saved, **Disable** (`DELETE /settings/google`, `google_settings::destroy`) does the same after a
    confirmation dialog. The dialog warns that the client ID, secret and domain are erased, and that without working
    email nobody can sign in afterwards. It ends with a `settings.google_turned_off` toast.

Saving the Google section shows a `settings.saved` toast.

## From the command line

`google:configure` does the same as the Google section, for a server where nobody can sign in yet (no Google client
and no working email). It prints the steps to create the OAuth client, with the redirect URI, then asks for the client
ID, the secret (hidden) and the optional domain:

```sh
bin/dev laravel google:configure
bin/dev laravel google:configure --client-id=… --client-secret=… --domain=example.com   # without prompts
```
