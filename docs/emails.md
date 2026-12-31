# Emails

How to read the emails that the application sends in development, preview them and add one.

## Read the emails sent

In development, the application sends its emails to [Mailpit](https://mailpit.axllent.org), never to real addresses.
Each checkout has its own Mailpit. To check that emails arrive, send the test email, then open Mailpit:

```sh
ddev laravel mail:test ann@example.com --locale fr
ddev mailpit
```

If an email doesn't show up in Mailpit, check that `.env` has `MAIL_MAILER=mailpit`.

## Preview an email

To see how an email looks without sending it, open <https://omnia.ddev.site/_dev/mail>. The page shows every email with
made-up data, in English or French, as HTML or plain text, at desktop or phone width. It exists only when `APP_ENV` is
`local`.

## Add an email

Create its mailable in `src/mail/`, its view in `resources/views/mail/` and its French text in `lang/fr.json`.
Then add its preview to `previews()` in `src/mail/mod.rs`. A test fails without the preview or the French text.

When you send it, wrap it in `FromSite`, so that its sender has the name of the main site, as
`src/jobs/send_sign_in_code.rs` does. The email of `mail:test` doesn't, since it must work without the database.
