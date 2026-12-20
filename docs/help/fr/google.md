---
section: installation
order: 3
permission: manage settings
---

# Activer la connexion Google

Avec la connexion Google, les gens se connectent avec leur compte Google plutôt qu’avec un code par courriel. Chaque
personne a quand même besoin d’un compte dans Omnia, avec l’adresse de son compte Google.

Il vous faut un compte Google qui peut créer des projets dans la
[console Google Cloud](https://console.cloud.google.com), et être administrateur d’Omnia.

## 1. Copier l’URI de redirection

Dans Omnia, ouvrez **Paramètres**, puis sélectionnez **Configurer** à côté de **Connexion Google**. Copiez l’**URI de
redirection autorisé**, comme `https://omnia.example.com/auth/google/callback`. Laissez la boîte de dialogue ouverte.

## 2. Créer le client OAuth chez Google

La console Google Cloud s’affiche dans la langue de votre compte Google; les libellés anglais sont entre parenthèses.

1. Ouvrez la [page des identifiants de la console Google Cloud](https://console.cloud.google.com/apis/credentials),
   dans le projet de votre choix (créez-en un au besoin).
2. Si Google le demande, configurez l’écran de consentement OAuth : le nom de l’application (Omnia), un courriel
   d’assistance et l’audience. Choisissez **Interne** (*Internal*) pour réserver la connexion à votre organisation
   Google Workspace.
3. Sélectionnez **Créer des identifiants** (*Create credentials*), puis **ID client OAuth** (*OAuth client ID*).
4. Comme **Type d’application** (*Application type*), choisissez **Application Web** (*Web application*).
5. Sous **URI de redirection autorisés** (*Authorized redirect URIs*), ajoutez l’URI copié depuis Omnia.
6. Sélectionnez **Créer** (*Create*). Google affiche l’**ID client** et le **Code secret du client**.

## 3. L’enregistrer dans Omnia

1. De retour dans la boîte de dialogue d’Omnia, collez l’**ID client** et le **Code secret du client**.
2. Pour n’accepter que les comptes de votre organisation Google Workspace, saisissez son domaine, comme `example.com`.
3. Sélectionnez **Enregistrer**.

Omnia vérifie le client auprès de Google avant de l’enregistrer. Une fois enregistré, **Connexion Google** indique
**Activée** et la page de connexion affiche **Continuer avec Google**.

Si une erreur s’affiche sous un champ :

| Erreur | Quoi faire |
| --- | --- |
| Un ID client Google se termine par .apps.googleusercontent.com | Copiez l’ID client au complet |
| Google ne trouve aucun client OAuth avec cet ID client | Vérifiez l’ID client, et que le client n’a pas été supprimé |
| Google a refusé ce code secret du client | Copiez de nouveau le code secret, ou créez-en un nouveau pour le client |
| Impossible de joindre Google | Réessayez plus tard; le serveur doit pouvoir joindre Google |

## Depuis le serveur

Quand personne ne peut se connecter à Omnia (pas d’envoi de courriels ni de connexion Google), configurez plutôt Google
depuis le serveur :

```sh
./omnia google:configure
```

La commande affiche l’URI de redirection et les étapes ci-dessus (en anglais), puis demande l’ID client, le code secret
et le domaine facultatif. Voir la [Référence du serveur](server-reference.md#commandes).

## La désactiver

Dans **Paramètres**, sélectionnez **Désactiver** à côté de **Connexion Google**, puis confirmez. L’ID client, le code
secret et le domaine sont effacés. Vérifiez d’abord que l’envoi de courriels fonctionne : sinon, plus personne ne
pourra se connecter.
