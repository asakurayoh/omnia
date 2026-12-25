use laravel::mail::{self, Email, Mailable};
use laravel::str;
use serde::Serialize;

use crate::actions::email_changes;
use crate::models::Locale;
use crate::support::typography::french;

pub const LOGIN_CODE_MINUTES: u32 = 10;

#[derive(Mailable)]
#[mail(subject = "{subject}")]
pub struct LoginCode {
    pub subject: String,
    pub code: String,
    pub minutes: u32,
    pub text: LoginCodeText,
}

#[derive(Serialize)]
pub struct LoginCodeText {
    pub heading: &'static str,
    pub intro: String,
    pub expires: String,
    pub ignore: &'static str,
    pub footer: String,
}

impl LoginCode {
    pub fn new(code: &str, locale: Locale) -> Self {
        let minutes = LOGIN_CODE_MINUTES;

        let (subject, text) = match locale {
            Locale::Fr => (
                "Votre code de connexion à Omnia".into(),
                LoginCodeText {
                    heading: "Votre code de connexion",
                    intro: french("Saisissez ce code pour vous connecter :"),
                    expires: format!("Il expire dans {minutes} minutes et ne peut servir qu’une fois."),
                    ignore: "Si vous n’avez pas demandé ce code, ignorez ce courriel.",
                    footer: "© Omnia. Tous droits réservés.".into(),
                },
            ),
            Locale::En => (
                "Your Omnia sign-in code".into(),
                LoginCodeText {
                    heading: "Your sign-in code",
                    intro: "Enter this code to sign in:".into(),
                    expires: format!("It expires in {minutes} minutes and works only once."),
                    ignore: "If you didn’t ask for this code, ignore this email.",
                    footer: "© Omnia. All rights reserved.".into(),
                },
            ),
        };

        Self {
            subject,
            code: code.to_owned(),
            minutes,
            text,
        }
    }
}

pub const CONFIRM_EMAIL_CHANGE_MINUTES: u32 = 60;

/// Sent to the new address: its link confirms the change.
#[derive(Mailable)]
#[mail(subject = "{subject}")]
pub struct ConfirmEmailChange {
    pub subject: String,
    pub url: String,
    pub text: ConfirmEmailChangeText,
}

#[derive(Serialize)]
pub struct ConfirmEmailChangeText {
    pub heading: &'static str,
    pub intro: String,
    pub button: &'static str,
    pub expires: String,
    pub ignore: String,
    pub footer: String,
}

impl ConfirmEmailChange {
    pub fn new(url: &str, locale: Locale) -> Self {
        let minutes = CONFIRM_EMAIL_CHANGE_MINUTES;

        let (subject, text) = match locale {
            Locale::Fr => (
                "Confirmez votre nouveau courriel pour Omnia".into(),
                ConfirmEmailChangeText {
                    heading: "Confirmez votre nouveau courriel",
                    intro: french("Pour que votre compte Omnia utilise désormais cette adresse, confirmez-la :"),
                    button: "Confirmer mon courriel",
                    expires: format!(
                        "Ce lien expire dans {minutes} minutes et ne peut servir qu’une fois. Vous devrez ensuite vous reconnecter."
                    ),
                    ignore: french(
                        "Si vous n’avez pas demandé ce changement, ignorez ce courriel : votre compte ne changera pas.",
                    ),
                    footer: "© Omnia. Tous droits réservés.".into(),
                },
            ),
            Locale::En => (
                "Confirm your new Omnia email".into(),
                ConfirmEmailChangeText {
                    heading: "Confirm your new email",
                    intro: "To make your Omnia account use this address from now on, confirm it:".into(),
                    button: "Confirm my email",
                    expires: format!(
                        "This link expires in {minutes} minutes and works only once. You will then sign in again."
                    ),
                    ignore: "If you didn’t ask for this change, ignore this email: your account won’t change.".into(),
                    footer: "© Omnia. All rights reserved.".into(),
                },
            ),
        };

        Self {
            subject,
            url: url.to_owned(),
            text,
        }
    }
}

pub const REVERT_EMAIL_CHANGE_DAYS: u32 = 3;

/// Sent to the old address, for the user's security, when someone asks to change it. Its link undoes the change.
#[derive(Mailable)]
#[mail(subject = "{subject}")]
pub struct EmailChangeRequested {
    pub subject: String,
    pub email: String,
    pub url: String,
    pub text: EmailChangeRequestedText,
}

#[derive(Serialize)]
pub struct EmailChangeRequestedText {
    pub heading: &'static str,
    pub intro: String,
    pub if_you: &'static str,
    pub if_not_you: String,
    pub button: &'static str,
    pub expires: String,
    pub footer: String,
}

impl EmailChangeRequested {
    pub fn new(email: &str, url: &str, locale: Locale) -> Self {
        let days = REVERT_EMAIL_CHANGE_DAYS;

        let (subject, text) = match locale {
            Locale::Fr => (
                "Demande de changement du courriel de votre compte Omnia".into(),
                EmailChangeRequestedText {
                    heading: "Changement de courriel demandé",
                    intro: french("Quelqu’un tente de changer le courriel de votre compte Omnia pour l’adresse suivante :"),
                    if_you: "Si c’est vous, ignorez ce courriel.",
                    if_not_you: french(
                        "Sinon, utilisez ce lien : votre adresse sera rétablie et toutes les sessions de votre compte seront fermées.",
                    ),
                    button: "Ce n’était pas moi",
                    expires: format!(
                        "Ce lien fonctionne pendant {days} jours, même si le changement a déjà été confirmé. Ce courriel vous est envoyé pour votre sécurité."
                    ),
                    footer: "© Omnia. Tous droits réservés.".into(),
                },
            ),
            Locale::En => (
                "Request to change your Omnia account email".into(),
                EmailChangeRequestedText {
                    heading: "Email change requested",
                    intro: "Someone is trying to change the email of your Omnia account to this address:".into(),
                    if_you: "If it’s you, ignore this email.",
                    if_not_you: "If it isn’t, use this link: your address will be put back and every session of your account will be ended.".into(),
                    button: "It wasn’t me",
                    expires: format!(
                        "This link works for {days} days, even if the change was already confirmed. This email is sent for your security."
                    ),
                    footer: "© Omnia. All rights reserved.".into(),
                },
            ),
        };

        Self {
            subject,
            email: email.to_owned(),
            url: url.to_owned(),
            text,
        }
    }
}

/// An email filled with made-up data, for the dev toolbar's previews. Its id is the name of its view.
pub struct Preview {
    pub id: &'static str,
    pub render: fn(Locale) -> laravel::Result<Email>,
}

/// Every email the application sends, so the previews show them all: add each new one here (see `docs/dev-toolbar.md`).
pub const PREVIEWS: &[Preview] = &[
    Preview {
        id: "login-code",
        render: |locale| mail::render(LoginCode::new("7KQ4ZM", locale)),
    },
    Preview {
        id: "confirm-email-change",
        render: |locale| {
            let url = email_changes::confirm_link(&str::ulid(), DEMO_TOKEN)?;

            mail::render(ConfirmEmailChange::new(&url, locale))
        },
    },
    Preview {
        id: "email-change-requested",
        render: |locale| {
            let url = email_changes::revert_link(&str::ulid(), DEMO_TOKEN)?;

            mail::render(EmailChangeRequested::new("ada.new@example.com", &url, locale))
        },
    },
];

const DEMO_TOKEN: &str = "k3Jd8sPq2LwX9vYb4NcR7tHm6GfZ1aEoU5iW0xTn";

pub fn preview(id: &str) -> Option<&'static Preview> {
    PREVIEWS.iter().find(|preview| preview.id == id)
}
