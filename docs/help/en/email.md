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

Add these lines to the `.env` file in Omnia’s folder, on the server:

```ini
MAIL_MAILER=resend
RESEND_API_KEY=re_…
MAIL_FROM_ADDRESS=omnia@example.com   # an address of the verified domain
MAIL_FROM_NAME=Omnia                  # optional: APP_NAME, or Omnia, by default
```

Restart the web server and the queue worker, which sends the emails: `sudo systemctl restart omnia omnia-worker` with
the units of [Install Omnia on a server](install.md#5-run-it-as-services).

## 3. Check it

Sign out, enter your address on the sign-in page and select **Email me a code**. The code should arrive within a minute.
If the sign-in page doesn’t offer a code, see
[The sign-in page doesn’t offer a code](troubleshooting.md#the-sign-in-page-doesnt-offer-a-code). If no email arrives,
see [Codes or confirmation links never arrive](troubleshooting.md#codes-or-confirmation-links-never-arrive).
