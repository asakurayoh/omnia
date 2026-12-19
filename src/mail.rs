use laravel::mail::Mailable;
use serde::Serialize;

use crate::models::Locale;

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
    pub intro: &'static str,
    pub expires: String,
    pub ignore: &'static str,
    pub footer: String,
}

impl LoginCode {
    pub fn new(code: &str, locale: Locale) -> Self {
        let app = &laravel::config().app.name;
        let minutes = LOGIN_CODE_MINUTES;

        let (subject, text) = match locale {
            Locale::Fr => (
                format!("Votre code de connexion à {app}"),
                LoginCodeText {
                    heading: "Votre code de connexion",
                    intro: "Saisissez ce code pour vous connecter :",
                    expires: format!("Il expire dans {minutes} minutes et ne peut servir qu’une fois."),
                    ignore: "Si vous n’avez pas demandé ce code, ignorez ce courriel.",
                    footer: format!("© {app}. Tous droits réservés."),
                },
            ),
            Locale::En => (
                format!("Your {app} sign-in code"),
                LoginCodeText {
                    heading: "Your sign-in code",
                    intro: "Enter this code to sign in:",
                    expires: format!("It expires in {minutes} minutes and works only once."),
                    ignore: "If you didn’t ask for this code, ignore this email.",
                    footer: format!("© {app}. All rights reserved."),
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
