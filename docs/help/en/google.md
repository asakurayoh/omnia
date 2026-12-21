---
section: administration
order: 5
permission: manage settings
---

# Turn on Google sign-in

With Google sign-in, users sign in with their Google account instead of a code by email. Only existing accounts sign
in: each user’s Google account must use the address of their Omnia account.

You need a Google account that can create projects in the [Google Cloud console](https://console.cloud.google.com), and
to be an Omnia administrator.

## 1. Copy the redirect URI

In Omnia, open **Settings**, then select **Configure** beside **Google sign-in**. Under **Client credentials**,
select **How do I get these credentials?**: the **Create the OAuth client** dialog opens over the first one, with the
steps below. Copy the redirect URI of its step 5, like `https://omnia.example.com/auth/google/callback`. Leave both
dialogs open while you work at Google.

## 2. Create the OAuth client at Google

1. Open the [Google Cloud console’s credentials page](https://console.cloud.google.com/apis/credentials), in a project
   of your choice (create one if needed).
2. If Google asks for it, configure the OAuth consent screen: the application’s name (Omnia), a support email, and the
   audience:
   - **Internal** when your users have accounts of your Google Workspace organization, and the project belongs to it:
     only its accounts can sign in.
   - **External** otherwise, for instance with personal Gmail accounts: any Google account goes through Google, and
     Omnia signs in only its existing accounts. Omnia asks Google only for the name, email address and profile, so
     this works while the application is in testing, without listing test users or publishing the application (see
     Google’s [Manage App Audience](https://support.google.com/cloud/answer/15549945)).
3. Select **Create credentials**, then **OAuth client ID**.
4. As **Application type**, pick **Web application**.
5. Under **Authorized redirect URIs**, add the URI copied from Omnia.
6. Select **Create**. Google shows the **Client ID** and the **Client secret**.

## 3. Save it in Omnia

1. Back in Omnia, select **Done** to go back to the form, then paste the **Client ID** and the **Client secret**.
2. To accept only the accounts of your Google Workspace organization, enter its domain, like `example.com`.
3. Select **Save**.

Omnia checks the client with Google before saving it. When it is saved, **Google sign-in** shows **Enabled** and the
sign-in page shows **Continue with Google**.

If an error shows under a field:

| Error | Solution |
| --- | --- |
| A Google client ID ends with .apps.googleusercontent.com | Copy the whole client ID |
| Google has no OAuth client with this client ID | Check the client ID, and that the client was not deleted |
| Google refused this client secret | Copy the secret again, or create a new one for the client |
| Google can’t be reached | Try again later; the server must be able to reach Google |

## From the server

When nobody can sign in to Omnia (no email delivery and no Google sign-in yet), set Google up from the server instead.
It works before setup too, for an Omnia without email delivery:

```sh
sudo -u omnia ./omnia google:configure
```

It shows the redirect URI and the steps above, then asks for the client ID, the secret and the optional domain. It
checks them with Google and saves them. To pass them as options, for a script, see the
[Server reference](server-reference.md#commands).

## Turn it off

In **Settings**, select **Disable** beside **Google sign-in**, then confirm. The client ID, secret and domain are
erased. Check first that email delivery works: otherwise, nobody can sign in afterwards.
