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
    'common.step': 'Step {step} of {total} – {name}',
    'common.add': 'Add',
    'common.edit': 'Edit',
    'common.delete': 'Delete',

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
    'errors.slug_format': 'Use only lowercase letters, digits and hyphens.',
    'errors.slug_taken': 'This slug is already used.',
    'errors.properties_required': 'Add at least one property.',
    'errors.email_taken': 'Another account already uses this address.',
    'errors.account_changed': 'Your account changed in the meantime. Reload the page and try again.',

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

    'nav.collection': 'My collection',
    'nav.settings': 'Settings',
    'nav.item_types': 'Item types',
    'nav.profile': 'Profile',
    'nav.logout': 'Log out',

    'profile.title': 'Profile',
    'profile.description': 'Your name and the email address you sign in with.',
    'profile.identity': 'Identity',
    'profile.name': 'Name',
    'profile.email_help':
        'A link is sent to the new address to confirm it. Your email only changes once you use it, and you then sign in again.',
    'profile.email_unchangeable': 'This server doesn’t send emails, so the address can’t be confirmed or changed.',
    'profile.saved': 'Profile saved.',
    'profile.confirmation_sent': 'A confirmation link was sent to {name}.',
    'profile.pending_title': 'Email change waiting for confirmation',
    'profile.pending_description':
        'Your email will become {email} once you use the link sent to it. The link expires after an hour.',
    'profile.cancel_change': 'Cancel the change',
    'profile.change_cancelled': 'Email change cancelled.',
    'profile.email_changed': 'Your email was changed. Sign in with your new address.',
    'profile.email_reverted': 'Your email was put back and every session ended. Sign in again.',

    'email_link.confirm_title': 'Confirm your new email',
    'email_link.confirm_description': 'The account of {account} will use {email} from now on.',
    'email_link.confirm_submit': 'Confirm',
    'email_link.revert_title': 'Put back your email',
    'email_link.revert_description':
        'The account of {account} will use {email} again, and any change waiting for confirmation will be cancelled.',
    'email_link.revert_submit': 'Put back my email',
    'email_link.signed_out': 'It will then be signed out on every device, to sign in again with this address.',
    'email_link.invalid_title': 'This link doesn’t work',
    'email_link.invalid_description': 'It has expired, was already used, or no longer applies.',
    'email_link.taken_title': 'Address already used',
    'email_link.taken_description': 'Another account now uses this address. An administrator can help you.',
    'email_link.to_app': 'Go to the application',

    'collection.title': 'My collection',
    'collection.welcome': 'Welcome, {name}.',

    'item_types.title': 'Item types',
    'item_types.description': 'The kinds of items you manage, with their names and properties.',
    'item_types.new': 'New item type',
    'item_types.empty_title': 'No item types yet',
    'item_types.empty_description':
        'An item type defines the shape of your items: what they are called and the properties they have.',
    'item_types.create_first': 'Create an item type',
    'item_types.property_count_one': '{count} property',
    'item_types.property_count_other': '{count} properties',
    'item_types.properties': 'Properties',
    'item_types.definition': 'Definition',
    'item_types.definition_title': 'Item type definition',
    'item_types.properties_title': 'Item type properties',
    'item_types.definition_of': 'Definition of {name}',
    'item_types.properties_of': 'Properties of {name}',
    'item_types.create': 'Create',
    'item_types.created': 'Item type {name} created.',
    'item_types.saved': 'Item type {name} saved.',
    'item_types.properties_saved': 'Properties of {name} saved.',
    'item_types.deleted': 'Item type {name} deleted.',
    'item_types.singular': 'Singular name',
    'item_types.plural': 'Plural name',
    'item_types.plural_suggestions': 'Suggestions',
    'item_types.gender': 'Gender in French',
    'item_types.gender_description': 'Agrees French text with the name.',
    'item_types.gender_example': 'For example, “{example}”.',
    'item_types.masculine': 'Masculine',
    'item_types.feminine': 'Feminine',
    'item_types.slug': 'Slug',
    'item_types.slug_description': 'Unique among item types.',
    'item_types.delete_title': 'Delete the {name} item type?',
    'item_types.delete_description': 'Its properties will be deleted too. This can’t be undone.',

    'properties.empty_title': 'No properties yet',
    'properties.empty_description': 'Properties are the fields every item of this type will have.',
    'properties.add': 'Add a property',
    'properties.add_title': 'New property',
    'properties.edit_title': 'Edit the property',
    'properties.label': 'Label',
    'properties.slug_description': 'Unique among the properties of this type.',
    'properties.kind': 'Type',
    'properties.kind_text': 'Text',
    'properties.kind_text_hint': 'A short line, like a name',
    'properties.kind_long_text': 'Long text',
    'properties.kind_long_text_hint': 'Paragraphs, like a description',
    'properties.kind_number': 'Number',
    'properties.kind_number_hint': 'A quantity or an amount',
    'properties.kind_boolean': 'Yes/No',
    'properties.kind_boolean_hint': 'A choice between yes and no',
    'properties.required': 'Required',
    'common.reorder': 'Drag to reorder',

    'settings.title': 'Settings',
    'settings.description': 'Application settings, visible to administrators only.',
    'settings.language_description': 'The language of the whole application.',
    'settings.google': 'Google sign-in',
    'settings.google_description': 'Let users sign in with their Google account.',
    'settings.configure': 'Configure',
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
    'settings.google_saved': 'Google sign-in saved.',
    'settings.google_turned_off': 'Google sign-in disabled.',
    'dev_toolbar.title': 'Dev toolbar',
    'dev_toolbar.open': 'Open the dev toolbar',
    'dev_toolbar.new_setup_token': 'New setup token',
    'dev_toolbar.login_code': 'Get a sign-in code',
    'dev_toolbar.unknown_email': 'No user has this address, so no code can sign in with it.',
    'dev_toolbar.sign_in': 'Sign in as',
    'dev_toolbar.sign_in_as': 'Sign in as {name}',
    'dev_toolbar.fake_google': 'Add a fake Google client',
    'dev_toolbar.remove_google': 'Remove the Google client',
    'dev_toolbar.language': 'Language',
    'dev_toolbar.theme': 'Theme',
    'dev_toolbar.theme_system': 'System',
    'dev_toolbar.theme_light': 'Light',
    'dev_toolbar.theme_dark': 'Dark',
    'dev_toolbar.reset': 'Reset the application',
    'dev_toolbar.reset_title': 'Reset the application?',
    'dev_toolbar.reset_description':
        'Every user, item type and setting will be erased, and everyone signed out. A new setup token will then be shown.',
    'dev_toolbar.copy': 'Copy',
    'dev_toolbar.copied': 'Copied',
    'dev_toolbar.emails': 'Emails',
    'mail_previews.title': 'Emails',
    'mail_previews.subject': 'Subject:',
    'mail_previews.language': 'Email language',
    'mail_previews.format': 'Format',
    'mail_previews.html': 'HTML',
    'mail_previews.text': 'Plain text',
    'mail_previews.device': 'Screen width',
    'mail_previews.desktop': 'Desktop',
    'mail_previews.mobile': 'Mobile',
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
    'common.step': 'Étape {step} de {total} – {name}',
    'common.add': 'Ajouter',
    'common.edit': 'Modifier',
    'common.delete': 'Supprimer',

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
    'errors.slug_format': 'Utilisez seulement des lettres minuscules, des chiffres et des traits d’union.',
    'errors.slug_taken': 'Ce slug est déjà utilisé.',
    'errors.properties_required': 'Ajoutez au moins une propriété.',
    'errors.email_taken': 'Un autre compte utilise déjà cette adresse.',
    'errors.account_changed': 'Votre compte a changé entre-temps. Rechargez la page et réessayez.',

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

    'nav.collection': 'Ma collection',
    'nav.settings': 'Paramètres',
    'nav.item_types': 'Types d’items',
    'nav.profile': 'Profil',
    'nav.logout': 'Se déconnecter',

    'profile.title': 'Profil',
    'profile.description': 'Votre nom et l’adresse courriel avec laquelle vous vous connectez.',
    'profile.identity': 'Identité',
    'profile.name': 'Nom',
    'profile.email_help':
        'Un lien est envoyé à la nouvelle adresse pour la confirmer. Votre courriel ne change qu’une fois le lien utilisé, puis vous vous reconnectez.',
    'profile.email_unchangeable':
        'Ce serveur n’envoie pas de courriels : l’adresse ne peut donc pas être confirmée ni changée.',
    'profile.saved': 'Profil enregistré.',
    'profile.confirmation_sent': 'Un lien de confirmation a été envoyé à {name}.',
    'profile.pending_title': 'Changement de courriel en attente de confirmation',
    'profile.pending_description':
        'Votre courriel deviendra {email} une fois le lien qui lui a été envoyé utilisé. Le lien expire après une heure.',
    'profile.cancel_change': 'Annuler le changement',
    'profile.change_cancelled': 'Changement de courriel annulé.',
    'profile.email_changed': 'Votre courriel a été changé. Connectez-vous avec votre nouvelle adresse.',
    'profile.email_reverted': 'Votre courriel a été rétabli et toutes les sessions ont été fermées. Reconnectez-vous.',

    'email_link.confirm_title': 'Confirmez votre nouveau courriel',
    'email_link.confirm_description': 'Le compte de {account} utilisera désormais {email}.',
    'email_link.confirm_submit': 'Confirmer',
    'email_link.revert_title': 'Rétablissez votre courriel',
    'email_link.revert_description':
        'Le compte de {account} utilisera de nouveau {email}, et tout changement en attente de confirmation sera annulé.',
    'email_link.revert_submit': 'Rétablir mon courriel',
    'email_link.signed_out':
        'Il sera ensuite déconnecté sur tous les appareils, pour se reconnecter avec cette adresse.',
    'email_link.invalid_title': 'Ce lien ne fonctionne pas',
    'email_link.invalid_description': 'Il a expiré, a déjà servi ou ne s’applique plus.',
    'email_link.taken_title': 'Adresse déjà utilisée',
    'email_link.taken_description':
        'Un autre compte utilise maintenant cette adresse. Un administrateur peut vous aider.',
    'email_link.to_app': 'Aller à l’application',

    'collection.title': 'Ma collection',
    'collection.welcome': 'Bienvenue, {name}.',

    'item_types.title': 'Types d’items',
    'item_types.description': 'Les sortes d’items que vous gérez, avec leurs noms et leurs propriétés.',
    'item_types.new': 'Nouveau type d’item',
    'item_types.empty_title': 'Aucun type d’item pour l’instant',
    'item_types.empty_description':
        'Un type d’item définit la forme de vos items : comment on les appelle et les propriétés qu’ils ont.',
    'item_types.create_first': 'Créer un type d’item',
    'item_types.property_count_one': '{count} propriété',
    'item_types.property_count_other': '{count} propriétés',
    'item_types.properties': 'Propriétés',
    'item_types.definition': 'Définition',
    'item_types.definition_title': 'Définition du type d’item',
    'item_types.properties_title': 'Propriétés du type d’item',
    'item_types.definition_of': 'Définition de {name}',
    'item_types.properties_of': 'Propriétés de {name}',
    'item_types.create': 'Créer',
    'item_types.created': 'Type d’item {name} créé.',
    'item_types.saved': 'Type d’item {name} enregistré.',
    'item_types.properties_saved': 'Propriétés de {name} enregistrées.',
    'item_types.deleted': 'Type d’item {name} supprimé.',
    'item_types.singular': 'Nom au singulier',
    'item_types.plural': 'Nom au pluriel',
    'item_types.plural_suggestions': 'Suggestions',
    'item_types.gender': 'Genre en français',
    'item_types.gender_description': 'Accorde les textes en français avec le nom.',
    'item_types.gender_example': 'Par exemple, « {example} ».',
    'item_types.masculine': 'Masculin',
    'item_types.feminine': 'Féminin',
    'item_types.slug': 'Slug',
    'item_types.slug_description': 'Unique parmi les types d’items.',
    'item_types.delete_title': 'Supprimer le type d’item {name}?',
    'item_types.delete_description': 'Ses propriétés seront aussi supprimées. Cette action est irréversible.',

    'properties.empty_title': 'Aucune propriété pour l’instant',
    'properties.empty_description': 'Les propriétés sont les champs qu’aura chaque item de ce type.',
    'properties.add': 'Ajouter une propriété',
    'properties.add_title': 'Nouvelle propriété',
    'properties.edit_title': 'Modifier la propriété',
    'properties.label': 'Libellé',
    'properties.slug_description': 'Unique parmi les propriétés de ce type.',
    'properties.kind': 'Type',
    'properties.kind_text': 'Texte',
    'properties.kind_text_hint': 'Une courte ligne, comme un nom',
    'properties.kind_long_text': 'Texte long',
    'properties.kind_long_text_hint': 'Des paragraphes, comme une description',
    'properties.kind_number': 'Nombre',
    'properties.kind_number_hint': 'Une quantité ou un montant',
    'properties.kind_boolean': 'Oui/Non',
    'properties.kind_boolean_hint': 'Un choix entre oui et non',
    'properties.required': 'Obligatoire',
    'common.reorder': 'Glisser pour réordonner',

    'settings.title': 'Paramètres',
    'settings.description': 'Paramètres de l’application, visibles par les administrateurs seulement.',
    'settings.language_description': 'La langue de toute l’application.',
    'settings.google': 'Connexion Google',
    'settings.google_description': 'Permettre aux utilisateurs de se connecter avec leur compte Google.',
    'settings.configure': 'Configurer',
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
    'settings.google_saved': 'Connexion Google enregistrée.',
    'settings.google_turned_off': 'Connexion Google désactivée.',
    'dev_toolbar.title': 'Barre de développement',
    'dev_toolbar.open': 'Ouvrir la barre de développement',
    'dev_toolbar.new_setup_token': 'Nouveau jeton d’installation',
    'dev_toolbar.login_code': 'Obtenir un code de connexion',
    'dev_toolbar.unknown_email': 'Aucun utilisateur n’a cette adresse : aucun code ne permet de s’y connecter.',
    'dev_toolbar.sign_in': 'Se connecter en tant que',
    'dev_toolbar.sign_in_as': 'Se connecter en tant que {name}',
    'dev_toolbar.fake_google': 'Ajouter un faux client Google',
    'dev_toolbar.remove_google': 'Retirer le client Google',
    'dev_toolbar.language': 'Langue',
    'dev_toolbar.theme': 'Thème',
    'dev_toolbar.theme_system': 'Système',
    'dev_toolbar.theme_light': 'Clair',
    'dev_toolbar.theme_dark': 'Sombre',
    'dev_toolbar.reset': 'Réinitialiser l’application',
    'dev_toolbar.reset_title': 'Réinitialiser l’application?',
    'dev_toolbar.reset_description':
        'Tous les utilisateurs, types d’items et paramètres seront effacés, et tout le monde sera déconnecté. Un nouveau jeton d’installation sera ensuite affiché.',
    'dev_toolbar.copy': 'Copier',
    'dev_toolbar.copied': 'Copié',
    'dev_toolbar.emails': 'Courriels',
    'mail_previews.title': 'Courriels',
    'mail_previews.subject': 'Objet :',
    'mail_previews.language': 'Langue du courriel',
    'mail_previews.format': 'Format',
    'mail_previews.html': 'HTML',
    'mail_previews.text': 'Texte brut',
    'mail_previews.device': 'Largeur d’écran',
    'mail_previews.desktop': 'Bureau',
    'mail_previews.mobile': 'Mobile',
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
    message: (message: string | null | undefined, replacements?: Record<string, string | number>) => string | undefined;
    /** Like `t.message`, with each replacement in bold, such as the name of what a toast is about. */
    boldMessage: (message: string, replacements: Record<string, string | number>) => ReactNode;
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

    t.message = (message: string | null | undefined, replacements?: Record<string, string | number>) =>
        message && isTranslationKey(message) ? t(message, replacements) : (message ?? undefined);

    t.boldMessage = (message: string, replacements: Record<string, string | number>) =>
        isTranslationKey(message)
            ? t.rich(
                  message,
                  Object.fromEntries(
                      Object.entries(replacements).map(([name, value]) => [
                          name,
                          createElement('strong', { className: 'font-semibold' }, value),
                      ]),
                  ),
              )
            : message;

    return t;
}

/** Translate into the application's language, shared by the server on every page. */
export function useTranslation(): Translate {
    return translator(usePage<{ locale: Locale }>().props.locale);
}
