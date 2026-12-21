---
section: administration
order: 5
permission: manage settings
---

# Activer la connexion Google

Avec la connexion Google, les utilisateurs se connectent avec leur compte Google plutôt qu’avec un code par courriel.
Seuls les comptes existants peuvent se connecter : le compte Google de chaque utilisateur doit utiliser l’adresse de son
compte Omnia.

Il vous faut un compte Google qui peut créer des projets dans la
[console Google Cloud](https://console.cloud.google.com), et être administrateur d’Omnia.

## 1. Copier l’URI de redirection

Dans Omnia, ouvrez **Paramètres**, puis sélectionnez **Configurer** à côté de **Connexion Google**. Sous
**Identifiants du client**, sélectionnez **Comment obtenir ces identifiants?** : la boîte de dialogue **Créer le client
OAuth** s’ouvre par-dessus la première, avec les étapes ci-dessous. Copiez l’URI de redirection de son étape 5, comme
`https://omnia.example.com/auth/google/callback`. Laissez les deux boîtes de dialogue ouvertes pendant que vous
travaillez chez Google.

## 2. Créer le client OAuth chez Google

La console Google Cloud s’affiche dans la langue de votre compte Google; les libellés anglais sont entre parenthèses.

1. Ouvrez la [page des identifiants de la console Google Cloud](https://console.cloud.google.com/apis/credentials),
   dans le projet de votre choix (créez-en un au besoin).
2. Si Google le demande, configurez l’écran de consentement OAuth : le nom de l’application (Omnia), un courriel
   d’assistance et l’audience :
   - **Interne** (*Internal*) quand vos utilisateurs ont des comptes de votre organisation Google Workspace, et que le
     projet lui appartient : seuls ses comptes peuvent se connecter.
   - **Externe** (*External*) sinon, par exemple avec des comptes Gmail personnels : tous les comptes Google passent
     l’étape de Google, et Omnia ne connecte que ses comptes existants. Omnia ne demande à Google que le nom, l’adresse
     courriel et le profil : cela fonctionne donc même quand l’application est en mode test (*Testing*), sans inscrire
     d’utilisateurs test ni publier l’application (voir
     [Manage App Audience](https://support.google.com/cloud/answer/15549945), chez Google).
3. Sélectionnez **Créer des identifiants** (*Create credentials*), puis **ID client OAuth** (*OAuth client ID*).
4. Comme **Type d’application** (*Application type*), choisissez **Application Web** (*Web application*).
5. Sous **URI de redirection autorisés** (*Authorized redirect URIs*), ajoutez l’URI copié depuis Omnia.
6. Sélectionnez **Créer** (*Create*). Google affiche l’**ID client** et le **Code secret du client**.

## 3. L’enregistrer dans Omnia

1. De retour dans Omnia, sélectionnez **Terminé** pour revenir au formulaire, puis collez l’**ID client** et le
   **Code secret du client**.
2. Pour n’accepter que les comptes de votre organisation Google Workspace, saisissez son domaine, comme `example.com`.
3. Sélectionnez **Enregistrer**.

Omnia vérifie le client auprès de Google avant de l’enregistrer. Une fois enregistré, **Connexion Google** indique
**Activée** et la page de connexion affiche **Continuer avec Google**.

Si une erreur s’affiche sous un champ :

| Erreur | Solution |
| --- | --- |
| Un ID client Google se termine par .apps.googleusercontent.com | Copiez l’ID client au complet |
| Google ne trouve aucun client OAuth avec cet ID client | Vérifiez l’ID client, et que le client n’a pas été supprimé |
| Google a refusé ce code secret du client | Copiez de nouveau le code secret, ou créez-en un nouveau pour le client |
| Impossible de joindre Google | Réessayez plus tard; le serveur doit pouvoir joindre Google |

## Depuis le serveur

Quand personne ne peut se connecter à Omnia (pas d’envoi de courriels ni de connexion Google), configurez plutôt Google
depuis le serveur. Cela fonctionne aussi avant la configuration, pour un Omnia sans envoi de courriels :

```sh
sudo -u omnia ./omnia google:configure
```

La commande affiche l’URI de redirection et les étapes ci-dessus (en anglais), puis demande l’ID client, le code secret
et le domaine facultatif. Elle les vérifie auprès de Google et les enregistre. Pour les passer en options, dans un
script, voir la [Référence du serveur](server-reference.md#commandes).

## La désactiver

Dans **Paramètres**, sélectionnez **Désactiver** à côté de **Connexion Google**, puis confirmez. L’ID client, le code
secret et le domaine sont effacés. Vérifiez d’abord que l’envoi de courriels fonctionne : sinon, plus personne ne
pourra se connecter.
