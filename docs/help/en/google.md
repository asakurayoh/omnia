---
section: installation
order: 3
permission: manage settings
---

# Turn on Google sign-in

With Google sign-in, people sign in with their Google account instead of a code by email. Each person still needs an
account in Omnia, with the address of their Google account.

You need a Google account that can create projects in the [Google Cloud console](https://console.cloud.google.com), and
to be an Omnia administrator.

## 1. Copy the redirect URI

In Omnia, open **Settings**, then select **Configure** beside **Google sign-in**. Copy the **Authorized redirect
URI**, like `https://omnia.example.com/auth/google/callback`. Keep the dialog open.

## 2. Create the OAuth client at Google

1. Open the [Google Cloud console's credentials page](https://console.cloud.google.com/apis/credentials), in a project
   of your choice (create one if needed).
2. If Google asks for it, configure the OAuth consent screen: the application's name (Omnia), a support email, and the
   audience. Pick **Internal** to keep sign-in to your Google Workspace organization.
3. Select **Create credentials**, then **OAuth client ID**.
4. As **Application type**, pick **Web application**.
5. Under **Authorized redirect URIs**, add the URI copied from Omnia.
6. Select **Create**. Google shows the **Client ID** and the **Client secret**.

## 3. Save it in Omnia

1. Back in Omnia's dialog, paste the **Client ID** and the **Client secret**.
2. To accept only the accounts of your Google Workspace organization, enter its domain, like `example.com`.
3. Select **Save**.

Omnia checks the client with Google before saving it. When it is saved, **Google sign-in** shows **Enabled** and the
sign-in page shows **Continue with Google**.

If an error shows under a field:

| Error | What to do |
| --- | --- |
| A Google client ID ends with .apps.googleusercontent.com | Copy the whole client ID |
| Google has no OAuth client with this client ID | Check the client ID, and that the client was not deleted |
| Google refused this client secret | Copy the secret again, or create a new one for the client |
| Google can’t be reached | Try again later; the server must be able to reach Google |

## From the server

When nobody can sign in to Omnia (no email delivery and no Google sign-in yet), set Google up from the server instead:

```sh
./omnia google:configure
```

It shows the redirect URI and the steps above, then asks for the client ID, the secret and the optional domain. See
the [Server reference](server-reference.md#commands).

## Turn it off

In **Settings**, select **Disable** beside **Google sign-in**, then confirm. The client ID, secret and domain are
erased. Check first that email delivery works: otherwise, nobody can sign in afterwards.
