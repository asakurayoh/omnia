---
section: installation
order: 2
permission: manage settings
---

# Set up email delivery

Omnia sends emails for sign-in codes and email address changes. It sends them through [Resend](https://resend.com).
Without email delivery, nobody can sign in with a code, and nobody can change their email address: Google sign-in is
then the only way in.

## 1. Prepare Resend

1. Create a Resend account.
2. Add your domain in Resend and add the DNS records it asks for, until the domain shows as verified.
3. Create an API key with permission to send emails.

## 2. Configure Omnia

Set these environment variables on the server:

```ini
MAIL_MAILER=resend
RESEND_API_KEY=re_…
MAIL_FROM_ADDRESS=omnia@example.com   # an address of the verified domain
MAIL_FROM_NAME=Omnia
```

Restart the web server and the queue worker. Emails are sent by the queue worker, so it must be running.

## 3. Check it

Sign out, enter your address on the sign-in page and select **Email me a code**. The code should arrive within a minute.
If the sign-in page doesn't offer a code, `MAIL_MAILER` is not `resend`. If no email arrives, see
[Troubleshooting](troubleshooting.md).
