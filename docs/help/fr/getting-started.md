---
section: start
order: 1
permission: manage settings
---

# Premiers pas

Dans ce tutoriel, vous configurez un Omnia tout neuf, vous vous connectez comme administrateur et vous créez votre
premier type d’item : des livres, avec un titre, un nombre de pages et le fait de les avoir lus ou non. Comptez une
dizaine de minutes.

Il vous faut :

- un Omnia installé et démarré, mais pas encore configuré (voir [Installer Omnia sur un serveur](install.md));
- un moyen de vous connecter : l’envoi de courriels (voir [Configurer l’envoi de courriels](email.md)), la connexion
  Google configurée depuis le serveur (voir [Activer la connexion Google](google.md#depuis-le-serveur)), ou les deux;
- un accès à la ligne de commande du serveur.

## 1. Obtenir le jeton de configuration

Tant qu’il n’a pas d’administrateur, Omnia demande un jeton de configuration, pour que seule une personne ayant accès au
serveur puisse se l’approprier. Sur le serveur, dans le dossier d’Omnia, lancez :

```sh
sudo -u omnia ./omnia setup:token
```

La commande affiche un jeton comme `4Q7P-K2ZD-9XWM`. Gardez-le sous la main.

## 2. Créer l’administrateur

1. Ouvrez l’adresse d’Omnia dans votre navigateur. Toutes les pages mènent à la page de configuration.
   Si c’est plutôt la page **Diagnostic** qui s’affiche, voir
   [Omnia n’est pas encore prêt](troubleshooting.md#omnia-nest-pas-encore-prêt).
2. Choisissez la langue de l’application : **English** ou **Français**. La page change aussitôt.
3. Saisissez le jeton de configuration, puis sélectionnez **Continuer**. Les majuscules, les espaces et les tirets n’ont
   pas d’importance.
4. Saisissez votre nom et votre adresse courriel, puis sélectionnez **Terminer la configuration**. C’est avec cette
   adresse que vous vous connecterez : avec la connexion Google, saisissez l’adresse de votre compte Google.

La page indique **Configuration terminée**. Sélectionnez **Me connecter**.

## 3. Se connecter

Avec l’envoi de courriels, connectez-vous avec un code :

1. Votre adresse est déjà remplie. Sélectionnez **M’envoyer un code**.
2. Ouvrez le courriel d’Omnia et saisissez son code de six caractères.
3. Sélectionnez **Se connecter**.

Avec la connexion Google seulement, sélectionnez **Continuer avec Google**, puis choisissez le compte Google de
l’adresse saisie à l’étape 2. Si vous avez indiqué un domaine Google Workspace, ce doit être un compte de ce
domaine.

Vous arrivez sur **Ma collection**. L’en-tête de l’application a aussi **Statistiques** et, parce que vous êtes
l’administrateur, **Types d’items**, **Types d’entités**, **Paramètres** et **Activité**. Sur un téléphone ou une
tablette, ces liens sont sous le bouton de menu, à droite de l’en-tête.

## 4. Créer le type d’item Livres

Un type d’item est une sorte de chose que vous collectionnez. Créez-en un pour les livres :

1. Dans l’en-tête de l’application (sur un téléphone ou une tablette, sous son bouton de menu, à droite), sélectionnez
   **Types d’items**, puis **Créer un type d’item**.
2. Dans **Nom au singulier**, tapez `Livre`. Omnia propose `Livres` comme pluriel et `livres` comme slug.
3. Dans **Genre en français**, gardez **Masculin** : les textes diront « Nouveau livre ».
4. Sélectionnez **Propriétés →**.

## 5. Ajouter ses propriétés, son en-tête et la disposition de sa carte

Les propriétés sont les champs qui décrivent un livre. Ajoutez-en trois :

1. Sélectionnez **Ajouter une propriété**. Dans **Libellé**, tapez `Titre`; gardez le type **Texte**, activez
   **Obligatoire**, puis sélectionnez **Ajouter**.
2. Ajoutez `Pages`, de type **Nombre**.
3. Ajoutez `Lu`, de type **Oui/Non**.
4. Sélectionnez **En-tête →**. Omnia propose `Titre` comme titre de chaque livre : gardez-le.
5. Sélectionnez **Disposition →**. Glissez `Pages` par sa poignée des **Propriétés disponibles** vers la colonne de
   gauche de la carte, et `Lu` vers sa colonne de droite, pour que la carte de chaque livre les affiche sous son titre.
6. Sélectionnez **Créer**.

Un message confirme **Type d’item Livres créé.**, et la page affiche une carte Livres avec 3 propriétés.

## Et ensuite

Vous avez un Omnia avec son administrateur et un premier type d’item. À partir d’ici :

- Permettez aux utilisateurs de se connecter avec Google, si ce n’est pas déjà fait :
  [Activer la connexion Google](google.md).
- Ajoutez votre premier livre sous **Ma collection** : [Gérer sa collection](my-collection.md).
- Ajoutez d’autres types d’items, ou modifiez Livres, depuis **Types d’items** dans l’en-tête de l’application (sur un
  téléphone ou une tablette, sous son bouton de menu, à droite).
- Découvrez à quoi sert chaque partie d’Omnia : [Types d’items, propriétés et items](concepts.md).
