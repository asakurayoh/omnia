import { usePage } from '@inertiajs/react';
import { Fragment, createElement, type ReactNode } from 'react';

export const locales = { en: 'English', fr: 'Français' } as const;

export type Locale = keyof typeof locales;

const en = {
    'common.email': 'Email',
    'common.save': 'Save',
    'common.continue': 'Continue',
    'common.back': 'Back',
    'common.cancel': 'Cancel',
    'common.optional': 'Optional',
    'common.help': 'More information',

    'errors.required': 'This field is required.',
    'errors.email': 'Enter a valid email address.',
    'errors.too_long': 'This value is too long.',
    'errors.invalid': 'This value is not valid.',
    'errors.too_many_attempts': 'Too many attempts. Try again later.',
    'errors.token_invalid': 'This setup token is not valid.',
    'errors.code_invalid': 'This code is not valid or has expired.',
    'errors.code_attempts': 'Too many wrong codes. Ask for a new one.',
    'errors.domain_invalid': 'Enter a domain only, like example.com.',
    'errors.google_unknown': 'No account uses this Google address. Ask an administrator to add you.',
    'errors.google_domain': 'Sign in with an account of your organization’s Google Workspace.',
    'errors.google_client_id_format': 'A Google client ID ends with .apps.googleusercontent.com.',
    'errors.google_client_unknown': 'Google has no OAuth client with this client ID.',
    'errors.google_secret_wrong': 'Google refused this client secret.',
    'errors.google_unreachable': 'Google can’t be reached to check the credentials. Try again later.',

    'setup.title': 'Set up {app}',
    'setup.step': 'Step {step} of {total}',
    'setup.token_help': 'To get the token, run {command} on the server.',
    'setup.language': 'Language',
    'setup.token': 'Setup token',
    'setup.administrator': 'Administrator account',
    'setup.name': 'Name',
    'setup.submit': 'Finish setup',
    'setup.done_title': 'Setup complete',
    'setup.done_ready': '{app} is ready.',
    'setup.done_sign_in': 'Sign in with the email address',
    'setup.go_to_login': 'Sign in',

    'login.title': 'Sign in to {app}',
    'login.google': 'Continue with Google',
    'login.or': 'or',
    'login.send_code': 'Email me a code',
    'login.unavailable_title': 'Sign-in is not configured',
    'login.unavailable':
        'Neither Google nor email sign-in is available. An administrator can run {command} on the server.',

    'code.title': 'Check your email',
    'code.description': 'Enter the code we emailed to {email}.',
    'code.only_existing': 'The code is only sent if an account exists for this address.',
    'code.label': 'One-time code',
    'code.expires': 'The code expires in {minutes} minutes.',
    'code.submit': 'Sign in',
    'code.resend': 'Send a new code',
    'code.resend_in': 'You can send a new code in {seconds}s',
    'code.sent': 'New code sent',
    'code.other_email': 'Use another email',

    'nav.dashboard': 'Dashboard',
    'nav.settings': 'Settings',
    'nav.logout': 'Log out',

    'dashboard.title': 'Dashboard',
    'dashboard.welcome': 'Welcome, {name}.',

    'settings.title': 'Settings',
    'settings.saved': 'Settings saved.',
    'settings.description': 'Application settings, visible to administrators only.',
    'settings.general': 'General',
    'settings.general_description': 'The language of the whole application, including emails.',
    'settings.google': 'Google sign-in',
    'settings.google_description': 'Let users sign in with their Google account.',
    'settings.google_create': 'Create the OAuth client',
    'settings.google_create_description':
        'In the Google Cloud console, create an OAuth client of type “Web application” with this redirect URI.',
    'settings.google_console': 'Open the Google Cloud console',
    'settings.callback_url': 'Authorized redirect URI',
    'settings.copy': 'Copy',
    'settings.copied': 'Copied to the clipboard.',
    'settings.google_credentials': 'Client credentials',
    'settings.google_credentials_description': 'Copy the credentials from the OAuth client you created.',
    'settings.client_id': 'Client ID',
    'settings.client_secret': 'Client secret',
    'settings.client_secret_set': 'A secret is saved. Leave empty to keep it.',
    'settings.client_secret_help': 'The client secret will be stored encrypted.',
    'settings.domain': 'Google Workspace domain',
    'settings.domain_help': 'Only accounts managed by this Workspace domain can sign in, like example.com.',
    'settings.google_enabled': 'Enabled',
    'settings.google_disabled': 'Not configured',
    'settings.google_turn_off': 'Disable',
    'settings.google_turn_off_title': 'Disable Google sign-in?',
    'settings.google_turn_off_description':
        'The client ID, client secret and Workspace domain will be erased. You will have to enter them again to re-enable Google sign-in.',
    'settings.google_turn_off_warning':
        'Users will then sign in with a code sent by email. If email delivery doesn’t work on this server, nobody will be able to sign in.',
    'settings.google_turned_off': 'Google sign-in disabled.',
} as const;

export type TranslationKey = keyof typeof en;

const fr: Record<TranslationKey, string> = {
    'common.email': 'Courriel',
    'common.save': 'Enregistrer',
    'common.continue': 'Continuer',
    'common.back': 'Retour',
    'common.cancel': 'Annuler',
    'common.optional': 'Facultatif',
    'common.help': 'Plus d’information',

    'errors.required': 'Ce champ est obligatoire.',
    'errors.email': 'Saisissez une adresse courriel valide.',
    'errors.too_long': 'Cette valeur est trop longue.',
    'errors.invalid': 'Cette valeur n’est pas valide.',
    'errors.too_many_attempts': 'Trop de tentatives. Réessayez plus tard.',
    'errors.token_invalid': 'Ce jeton d’installation n’est pas valide.',
    'errors.code_invalid': 'Ce code n’est pas valide ou a expiré.',
    'errors.code_attempts': 'Trop de codes erronés. Demandez-en un nouveau.',
    'errors.domain_invalid': 'Saisissez seulement un domaine, par exemple example.com.',
    'errors.google_unknown':
        'Aucun compte n’utilise cette adresse Google. Demandez à un administrateur de vous ajouter.',
    'errors.google_domain': 'Connectez-vous avec un compte Google Workspace de votre organisation.',
    'errors.google_client_id_format': 'Un ID client Google se termine par .apps.googleusercontent.com.',
    'errors.google_client_unknown': 'Google ne trouve aucun client OAuth avec cet ID client.',
    'errors.google_secret_wrong': 'Google a refusé ce code secret du client.',
    'errors.google_unreachable': 'Impossible de joindre Google pour vérifier les identifiants. Réessayez plus tard.',

    'setup.title': 'Configurer {app}',
    'setup.step': 'Étape {step} sur {total}',
    'setup.token_help': 'Pour obtenir le jeton, lancez {command} sur le serveur.',
    'setup.language': 'Langue',
    'setup.token': 'Jeton d’installation',
    'setup.administrator': 'Compte administrateur',
    'setup.name': 'Nom',
    'setup.submit': 'Terminer la configuration',
    'setup.done_title': 'Configuration terminée',
    'setup.done_ready': '{app} est prêt.',
    'setup.done_sign_in': 'Connectez-vous avec l’adresse courriel',
    'setup.go_to_login': 'Me connecter',

    'login.title': 'Connexion à {app}',
    'login.google': 'Continuer avec Google',
    'login.or': 'ou',
    'login.send_code': 'M’envoyer un code',
    'login.unavailable_title': 'La connexion n’est pas configurée',
    'login.unavailable':
        'Ni Google ni le courriel ne sont disponibles. Un administrateur peut lancer {command} sur le serveur.',

    'code.title': 'Consultez vos courriels',
    'code.description': 'Saisissez le code reçu par courriel à {email}.',
    'code.only_existing': 'Le code n’est envoyé que si un compte existe pour cette adresse.',
    'code.label': 'Code à usage unique',
    'code.expires': 'Le code expire dans {minutes} minutes.',
    'code.submit': 'Se connecter',
    'code.resend': 'Envoyer un nouveau code',
    'code.resend_in': 'Vous pourrez envoyer un nouveau code dans {seconds} s',
    'code.sent': 'Nouveau code envoyé',
    'code.other_email': 'Utiliser un autre courriel',

    'nav.dashboard': 'Tableau de bord',
    'nav.settings': 'Paramètres',
    'nav.logout': 'Se déconnecter',

    'dashboard.title': 'Tableau de bord',
    'dashboard.welcome': 'Bienvenue, {name}.',

    'settings.title': 'Paramètres',
    'settings.saved': 'Paramètres enregistrés.',
    'settings.description': 'Paramètres de l’application, visibles par les administrateurs seulement.',
    'settings.general': 'Général',
    'settings.general_description': 'La langue de toute l’application, courriels compris.',
    'settings.google': 'Connexion Google',
    'settings.google_description': 'Permettre aux utilisateurs de se connecter avec leur compte Google.',
    'settings.google_create': 'Créer le client OAuth',
    'settings.google_create_description':
        'Dans la console Google Cloud, créez un client OAuth de type « Application Web » avec cet URI de redirection.',
    'settings.google_console': 'Ouvrir la console Google Cloud',
    'settings.callback_url': 'URI de redirection autorisé',
    'settings.copy': 'Copier',
    'settings.copied': 'Copié dans le presse-papiers.',
    'settings.google_credentials': 'Identifiants du client',
    'settings.google_credentials_description': 'Copiez les identifiants depuis le client OAuth que vous avez créé.',
    'settings.client_id': 'ID client',
    'settings.client_secret': 'Code secret du client',
    'settings.client_secret_set': 'Un code secret est enregistré. Laissez vide pour le conserver.',
    'settings.client_secret_help': 'Le code secret du client sera enregistré chiffré.',
    'settings.domain': 'Domaine Google Workspace',
    'settings.domain_help':
        'Seuls les comptes gérés par ce domaine Workspace peuvent se connecter, par exemple example.com.',
    'settings.google_enabled': 'Activée',
    'settings.google_disabled': 'Non configurée',
    'settings.google_turn_off': 'Désactiver',
    'settings.google_turn_off_title': 'Désactiver la connexion Google?',
    'settings.google_turn_off_description':
        'L’ID client, le code secret du client et le domaine Workspace seront effacés. Pour réactiver la connexion Google, il faudra les saisir à nouveau.',
    'settings.google_turn_off_warning':
        'Les utilisateurs se connecteront alors avec un code envoyé par courriel. Si l’envoi de courriels ne fonctionne pas sur ce serveur, personne ne pourra se connecter.',
    'settings.google_turned_off': 'Connexion Google désactivée.',
};

const translations: Record<Locale, Record<TranslationKey, string>> = { en, fr };

export type Translate = {
    (key: TranslationKey, replacements?: Record<string, string | number>): string;
    /** Like `t`, but placeholders may be elements, such as `{ command: <code>…</code> }`. */
    rich: (key: TranslationKey, replacements: Record<string, ReactNode>) => ReactNode;
    /**
     * Translate a message from the server. The server sends keys like `errors.required` so that it
     * never has to know the language; anything else (a framework message) is shown as it came.
     */
    message: (message: string | null | undefined) => string | undefined;
};

function isTranslationKey(key: string): key is TranslationKey {
    return key in en;
}

export function translator(locale: Locale): Translate {
    const t = (key: TranslationKey, replacements: Record<string, string | number> = {}) =>
        translations[locale][key].replace(/\{(\w+)\}/g, (match, name: string) =>
            name in replacements ? String(replacements[name]) : match,
        );

    t.rich = (key: TranslationKey, replacements: Record<string, ReactNode>) =>
        translations[locale][key]
            .split(/(\{\w+\})/)
            .map((part, index) => createElement(Fragment, { key: index }, replacements[part.slice(1, -1)] ?? part));

    t.message = (message: string | null | undefined) =>
        message && isTranslationKey(message) ? t(message) : (message ?? undefined);

    return t;
}

/** Translate into the application's language, shared by the server on every page. */
export function useTranslation(): Translate {
    return translator(usePage<{ locale: Locale }>().props.locale);
}
