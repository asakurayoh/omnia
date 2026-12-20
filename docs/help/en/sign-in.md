---
section: using
order: 2
public: true
---

# Sign in

Omnia has no passwords. You sign in with your Google account, or with a code sent to your email address. Either way,
you need an existing Omnia account: Omnia has no sign-up form.

## With Google

1. On the sign-in page, select **Continue with Google**.
2. Pick the Google account that uses the same email address as your Omnia account.

The button only shows when an administrator has turned Google sign-in on. When they limit it to a Google Workspace
domain, like `example.com`, only the accounts of that domain sign in: Omnia refuses the others.

## With a code by email

1. On the sign-in page, enter your email address and select **Email me a code**.
2. Open the email from Omnia. It holds a six-character code, like `K2ZD9X`.
3. Enter the code and select **Sign in**. Case, spaces and dashes don’t matter.

The code works once, for 10 minutes. If it doesn’t arrive, wait a minute, then select **Send a new code**: the page
counts down until you can. Up to 5 codes can be sent to an address in an hour.

After 5 wrong codes in an hour, the code stops working: ask for a new one.

## Sign out

Omnia remembers you on this browser until you sign out. To sign out, open the menu under your initials, at the top
right, and select **Log out**.

## When it doesn’t work

| What you see | Solution |
| --- | --- |
| No email arrives | Check your spam folder. The code is only sent if an account uses this address: check that it is your account’s address. |
| “No account uses this Google address” | Sign in with the Google account that uses your Omnia account’s address. |
| “Sign in with an account of your organization’s Google Workspace” | Use your work Google account. |
| “Too many attempts” | Wait an hour, then try again. |
| You lost your email and can’t sign in with Google either | Ask whoever installed Omnia: they can give your account another address from the server. If you can still sign in, change your address from your profile instead. |
| “Sign-in is not configured” | Neither way works on this server yet. Tell the administrator. |

To know why Omnia works this way, see [How sign-in works](how-sign-in-works.md).

You don’t need to be signed in to read this page: the **Need help?** link, on the sign-in page and on the page where
you enter the code, leads to it.
