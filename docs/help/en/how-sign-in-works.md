---
section: using
order: 3
public: true
---

# How sign-in works

Omnia has no passwords and no sign-up form. This page explains why, and what it means for you.

## No passwords

A password is one more secret to choose, remember and protect, and it is often reused from another site. Omnia relies
instead on what you already secure: your Google account, or your email inbox. To sign in, you prove that you control
one of them, by choosing your Google account or by entering a code sent to your address.

So the security of your Omnia account is that of your email and Google accounts. Protect them well, for instance with
two-step verification.

## No sign-up

Omnia holds a private collection, so it has no sign-up. Its only account is the administrator’s, created when Omnia is
set up. If needed, whoever installed Omnia changes its address from the server. Only this account can sign in.

For the same reason, the sign-in page never tells whether an address has an account: it says it sent a code either
way. Someone trying addresses learns nothing.

## Codes by email

A code is short to type, works once and expires after 10 minutes. Omnia limits how many codes it sends and how many
wrong codes it accepts, so that guessing one is not possible. Simple bots are turned away from the form too.

Codes only exist when the server can send emails. Otherwise, the sign-in page doesn’t offer them.

## Google

With Google, Omnia matches the Google account with your Omnia account by its verified email address, then remembers
the link: changing your address at Google later doesn’t lock you out. An administrator can limit Google sign-in to the
accounts of one Google Workspace organization.

## Changing your address

Since your email address is how you prove who you are, changing it is protected twice: the new address must be
confirmed by a link, and the old one receives a link to undo the change for 3 days. Once you are signed in, the help
page **Change your name, email or theme** explains how.

## What Omnia records

Omnia records each sign-in and sign-out, with the IP address it came from, in an activity log that administrators can
read. Changes to your email address are recorded there too. A refused attempt goes to the server’s logs instead, with the
email address tried and the IP address, never the code.
