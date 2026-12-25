---
section: administration
order: 4
permission: manage settings
---

# Settings

**Settings**, in the application’s header (on a phone or a tablet, under its menu button, at the right), holds the
settings that apply to all of Omnia. Only administrators see it. They are saved in Omnia’s database, so they survive
updates.

| Setting | What it does |
| --- | --- |
| **Language** | The language of the whole application, **English** or **Français**, for everyone. It is saved as soon as you pick it. |
| **Google sign-in** | Lets users sign in with their Google account. **Enabled** or **Not configured**. See [Turn on Google sign-in](google.md). |
| **Assistants** | Lets each user connect an AI assistant, like Claude, to their own collection. **Enabled** or **Disabled**, which it is until you enable it. See [Connect an AI assistant](assistants.md). |

## Google sign-in

**Configure** opens a dialog with:

| Field | Description |
| --- | --- |
| **Client ID** | The OAuth client ID from Google, ending with `.apps.googleusercontent.com` |
| **Client secret** | Its secret, stored encrypted. Once saved, leave it empty to keep it |
| **Google Workspace domain** | Optional. Only accounts of this domain, like `example.com`, may sign in with Google |

The **Client ID** and the **Client secret** get a `*` once any of the three fields is filled: Google sign-in needs both.
A secret already saved has none.

Under **Client credentials**, **How do I get these credentials?** opens the steps to create the OAuth client in the
Google Cloud console, over the form. Step 5 shows the redirect URI to register at Google, with a **Copy** button; it
comes from Omnia’s address on the server.

Omnia checks the credentials with Google before saving them. **Disable** erases the client ID, secret and domain; it
asks first.

## Assistants

**Enable** adds **Assistants** to everyone’s menu, under the account button at the top right. Each user then chooses
which assistant to connect, and whether it may write. An assistant on the Internet, like claude.ai, can only reach Omnia
if Omnia is on the Internet too, over HTTPS.

**Disable** asks first. Every connected assistant loses access at once. The connections are kept, and work again if you
enable assistants later.

## Email

Email delivery is not a setting: it is configured on the server. See [Set up email delivery](email.md).
