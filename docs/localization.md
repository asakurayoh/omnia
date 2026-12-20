# Localization

Omnia runs in one language for everyone, English or French, chosen during [setup](setup.md) and changed later in the
admin settings. There is no per-user language.

## Where the language lives

The language is the `locale` column of the single `settings` row (`app::models::Setting`, with the `Locale` enum: `en`
or `fr`). Read it with `Setting::current()`, which creates the row with its defaults the first time it is needed.

`HandleInertiaRequests` shares it with every page as the `locale` prop, and the root view sets
`<html lang="…">` from it.

## Translating pages

All interface text lives in `resources/js/lib/i18n.ts`: one dictionary per language, with the English one defining the
keys. TypeScript fails the build if the French dictionary misses a key. The help is the exception: each page is a
Markdown file per language in `docs/help/`, shown in the application's language (see [help pages](help-pages.md)).

```tsx
const t = useTranslation();

t('login.title', { app: name });                             // placeholders: {app}
t.rich('setup.token_help', { command: <code>…</code> });     // placeholders that are elements
```

`useTranslation()` uses the shared `locale`. A page that lets the user pick a language before it is saved (setup) builds
its own translator with `translator(locale)`.

Setup and the settings page both pick the language with `LanguageToggle`
(`resources/js/components/language-toggle.tsx`): a segmented control (`components/ui/segmented-control.tsx`) with one
item per entry of `locales` in `i18n.ts`, one of them always selected.

## Messages from the server

The server never writes user-facing text in a given language. Validation errors, `invalid!` errors and flashed
statuses are **translation keys**, such as `errors.required` or `errors.token_invalid`, and pages pass them through
`t.message(...)`:

```rust
#[validate(required.message("errors.required"), email.message("errors.email"))]
email: String,

invalid!(token => "errors.token_invalid");
```

```tsx
<FieldError>{t.message(errors.email)}</FieldError>
```

`t.message` translates a known key and shows anything else as it came, so a framework message without a key still
appears (in English). Add the key to both dictionaries whenever the server starts sending a new one.

Handlers flash toasts with `support::toast`. A toast whose message has placeholders sends their values in `params`,
which `useFlashToast` passes to `t.boldMessage(message, params)`: it translates like `t.message`, with each value in
bold ([toast rule](design.md#feedback)).

## Emails

Emails are rendered on the server in the application's language. Each mailable picks its texts from the `Locale` it is
given (see `src/mail.rs`), and callers pass `Setting::current().await?.locale`.
