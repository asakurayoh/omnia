---
section: using
order: 4
---

# Change your profile or theme

Your profile holds your name, the email address you sign in with and your picture. Select the account button, at the top
right: it shows a user icon, or the picture you chose. In its menu, **Profile** opens your profile, and the **Theme**
row sets the theme you see Omnia in.

## Choose a light or dark theme

Select the account button, at the top right. The **Theme** row shows three icons. Select one:

- **System** (a monitor) follows your device: Omnia turns dark when your computer or phone does. This is the theme
  every account starts with.
- **Light** (a sun) stays light, even when your device is in dark mode.
- **Dark** (a moon) stays dark, even when your device is in light mode.

The page changes at once and the menu or the panel stays open, so you can try another. With a keyboard, in a wide
window, the Down and Up arrows reach the icons, Left and Right move between them, and Enter selects one. In a narrow
window, Tab reaches the icons, and Left and Right select one.

The theme belongs to your account, not to your browser: signed in on another computer or phone, Omnia shows the theme
you chose. Pages you see before signing in, like the sign-in page, follow your device, so they may be light after you
sign out.

## Change your name

Type the new name and select **Save**. It changes at once.

## Choose your picture

The account button at the top right shows your picture. Only you see it. In your profile, under **Picture**, select one
of these, then **Save**:

- **Icon**: the user icon, the same for everyone. Every account starts with it.
- **Gravatar**: the picture that [gravatar.com](https://gravatar.com) has for your email address.
- **My image**: an image that you upload.

The large preview shows what you selected. The button at the top right changes once you save.

### Use your Gravatar

Without a picture on gravatar.com, or when Omnia can’t reach the site, your profile says that none was found and the
icon shows. Once you add or change a picture there, Omnia can take 5 minutes to find a new one, and a day to show a
changed one. After you [change your email address](#change-your-email-address), Omnia looks for the picture of the new
address.

**What Gravatar receives:** a code made from your email address (its SHA-256 hash), as soon as you select **Gravatar**,
even before you save. Someone who already knows your address can recognize it from this code. The Omnia server asks for
the picture, not your browser, so Gravatar receives neither your network address nor anything about your device. If you
never select **Gravatar**, it receives nothing.

### Use your own image

1. Select **My image**, then choose an image. On a computer, you can also drop it on the dashed square, or on the
   image already there to replace it. It can be a JPEG, a PNG, a WebP or an AVIF, of 10 MB at most.
2. Move the frame over the part of the image to show, and resize it by its corners, down to a third of the image’s
   shorter side. With a keyboard, Tab reaches the frame, then each corner, and the arrows move them, faster with Shift.
3. Select **Save**.

You can move the frame again later, without uploading the image again. Under the image, the first button replaces it and
the bin removes it, once you save. If you go back to **Icon** or **Gravatar**, Omnia keeps your image and its frame, so
that you can return to them. To delete the image, select the bin, then another picture, then **Save**.

## Change your email address

You can change your address only when the server sends emails. Otherwise, the email field can’t be changed: ask
whoever installed Omnia, who can give your account another address from the server.

Omnia changes your address only once you prove you can read the new one.

1. In your profile, type the new address and select **Save**. A confirmation link is sent to the new address, and your
   profile says the change is waiting for confirmation.
2. Open the email at the new address and select its link, within an hour.
3. On the page that opens, check the name of the account and the new address, then select **Confirm**.

You are then signed out everywhere, and your [AI assistants](assistants.md) are disconnected. Sign in again with the new
address. If you sign in with Google, use the Google
account of the new address.

To give up before confirming, select **Cancel the change** in your profile. Asking for another address replaces the
change waiting for confirmation. You can ask for 5 changes an hour; past that, Omnia says “Too many attempts”.

## If you didn’t ask for the change

When someone asks to change your address, Omnia also warns your current address. If it wasn’t you:

1. In that warning email, select **It wasn’t me**. The link works for 3 days, even after the change is confirmed.
2. On the page that opens, select **Put back my email**.

Your old address is back, any change waiting for confirmation is cancelled, and every session on your account ends,
including the one that asked for the change. Every AI assistant is disconnected. Sign in again.
