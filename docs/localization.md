# Localization

Omnia runs in one language for everyone, English or French, chosen during [setup](setup.md) and changed later in the
admin settings. There is no per-user language. Only the
[diagnostics page](#the-diagnostics-page), which can't read the settings, follows the browser's.

## Where the language lives

The language is the `locale` column of the single `settings` row (`app::models::Setting`, with the `Locale` enum: `en`
or `fr`). Read it with `Setting::current()`, which creates the row with its defaults the first time it is needed.

`HandleInertiaRequests` shares it with every page as the `locale` prop, and the root view sets
`<html lang="…">` from it.

## Translating pages

All interface text lives in `resources/js/lib/i18n.ts`: one dictionary per language, with the English one defining the
keys. TypeScript fails the build if the French dictionary misses a key. There are three exceptions: the
[diagnostics page](#the-diagnostics-page) and the [page without a connection](#the-page-without-a-connection), whose
texts are in Rust, and the help. Each help page is a
Markdown file per language in `docs/help/`, shown in the application's language (see [help pages](help-pages.md)).

```tsx
const t = useTranslation();

t('common.page', { page, total });                           // placeholders: {page}, {total}
t.rich('setup.token_help', { command: <code>…</code> });     // placeholders that are elements
```

`useTranslation()` uses the shared `locale`. A page that lets the user pick a language before it is saved (setup) builds
its own translator with `translator(locale)`. Either way, `t.locale` is the language it translates into.

Setup and the settings page both pick the language with `LanguageToggle`
(`resources/js/components/language-toggle.tsx`): a segmented control (`components/ui/segmented-control.tsx`) with one
item per entry of `locales` in `i18n.ts`, one of them always selected.

## Agreeing with a type's name

A sentence that puts an article or an adjective before the name of an item type or an entity type has one key per form
of the name, so the dictionaries stay plain sentences: `_masculine` and `_feminine` for its French gender, each with a
`_vowel` variant for a name that starts with a vowel sound. Both dictionaries have the four keys, even where the text
doesn't change: English text only differs between a key and its `_vowel` variant. `nameForm(name, gender, locale)` in
`resources/js/lib/text.ts` gives the suffix, as in `newItemTitle` (`resources/js/components/items/item-title.tsx`):

```tsx
t(`items.new_${nameForm(name, gender, t.locale)}`, { name }); // « Nouvel album »
```

`startsWithVowel` decides by the first letter, accents aside. French takes an `h` as mute (« Nouvel harmonica »);
English only in a few words, like “an hour”. Add an exception there when a name needs one, such as an aspirated `h`
in French or “a uniform” in English. Its Vitest tests are in `text.test.ts`.

The title of an item or an entity has no gender, but « de » still elides before it: « Copié d’Élisabeth Vonarburg ».
Such a sentence has two keys, like `items.copied_from` and `items.copied_from_vowel`, that `startsWithVowel` chooses
between.

## Messages from the server

The server never writes user-facing text in a given language, except in the emails, on [the diagnostics
page](#the-diagnostics-page) and in the [dates](item-types.md#precision-of-a-date) that the [stored
titles](entities.md#the-title) show. Validation errors, `invalid!` errors and flashed statuses are **translation keys**,
such as `errors.required` or `errors.token_invalid`, and pages pass them through `t.message(...)`:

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

A message with placeholders carries their values after the key, written like the query of an address:
`errors.between?min=1450&max=2100` fills in “Enter a number between {min} and {max}.”. A name needs encoding, which
`support::messages::naming` does: `errors.slug_taken_in?names=Records%2C+Films` fills in “This slug is already used by
another property of {names}.”. A list that the page joins, with the “or” or the “and” of its language, repeats its
parameter (`support::messages::with_params`): `errors.at_least_one?any=Title&any=Series` reads “Enter a value for Title
or Series.”. `any` takes “or” (`t.either`), and any other name takes “and” (`t.list`). The page writes its own messages
the same way when it checks a rule that the server checks too (`resources/js/lib/property-rules.ts`).

One error carries data instead: `duplicate`, whose message is the title of an existing
[entity](entities.md#duplicates), which the page puts in a sentence of its own.

Handlers flash toasts with `support::toast`. A toast whose message has placeholders sends their values in `params`,
which `useFlashToast` passes to `t.boldMessage(message, params)`: it translates like `t.message`, with each value in
bold ([toast rule](design.md#feedback)).

## Emails

Emails are rendered on the server in the application's language. Each mailable picks its texts from the `Locale` it is
given (see `src/mail.rs`), and callers pass `Setting::current().await?.locale`.

## The diagnostics page

The [diagnostics page](setup.md#diagnostics) must show without the settings nor the interface's files, so its texts are
in Rust, in both languages, in `src/diagnostics.rs`. Its language is the one its toggle chose (`?lang=en` or
`?lang=fr`), else the browser's.

## The page without a connection

The page that shows [without a connection](deployment.md#without-a-connection) loads nothing, so its texts are in Rust,
in both languages, in `src/offline.rs`. It is in the application's language: a change of language replaces the page that
the devices keep.

## French typography

French text follows the Quebec rules of the [OQLF][oqlf-spacing]: a space before `:` and inside `« »`, none before `;`,
`!` and `?`. Type ordinary spaces, never a non-breaking one: where the text is shown, the space before `:` and inside
`« »` becomes a non-breaking space (U+00A0), so a line never breaks between a word and its `:` or inside quotes.

- **Interface:** `translator` applies it to each French string of `i18n.ts`, before its placeholders are replaced, so a
  value such as a user's name stays as it is.
- **Help:** `build.rs` applies it to the text of the French pages, never to code (see
  [help pages](help-pages.md#how-it-is-built)).
- **Emails:** pass each French text that contains a `:` or `« »` through `support::typography::french`, as `src/mail.rs`
  does. It applies to the whole text, values included, such as the name of an account. Only the HTML body keeps the
  non-breaking spaces: the plain-text body the framework generates from it has ordinary ones.
- **Diagnostics page:** `Language::say` applies it to the French sentences; `Language::pick`, for short labels, doesn't.

The rule lives in `src/support/typography.rs`, which `build.rs` includes too, and in `frenchTypography` in `i18n.ts`.

[oqlf-spacing]: https://vitrinelinguistique.oqlf.gouv.qc.ca/22039/la-typographie/espacement/espacement-avant-et-apres-les-signes-de-ponctuation-et-les-symboles
