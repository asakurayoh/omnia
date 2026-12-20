---
section: installation
order: 4
permission: manage settings
---

# Reprendre l’accès à Omnia

Voici les moyens de rentrer quand la connexion échoue pour un administrateur. Ils demandent tous la ligne de commande
du serveur, dans le dossier d’Omnia.

## Personne ne peut se connecter

La page de connexion indique **La connexion n’est pas configurée** quand ni les codes par courriel ni Google ne
fonctionnent. Au choix :

- configurez l’envoi de courriels : voir [Configurer l’envoi de courriels](email.md);
- configurez la connexion Google depuis le serveur :

  ```sh
  ./omnia google:configure
  ```

  La commande explique comment créer le client OAuth chez Google (voir [Activer la connexion Google](google.md)), puis
  demande l’ID client, le code secret et un domaine Google Workspace facultatif. Elle les vérifie auprès de Google et
  les enregistre.

## La connexion Google ne fonctionne plus

Si la connexion Google échoue pour tout le monde (le client a été supprimé chez Google, par exemple) et que l’envoi de
courriels fonctionne, désactivez Google pour que les gens se connectent par code :

```sh
./omnia google:disable
```

La commande demande une confirmation. Configurez ensuite Google de nouveau avec
[Activer la connexion Google](google.md).

## Le jeton d’installation a été divulgué

Avant la création de l’administrateur, quiconque a le jeton d’installation peut s’approprier Omnia. S’il a été
divulgué, remplacez-le :

```sh
./omnia setup:token --regenerate
```

L’ancien jeton cesse aussitôt de fonctionner. Une fois l’administrateur créé, la page de configuration disparaît et la
commande refuse de s’exécuter.

## La clé de chiffrement a été perdue ou changée

`APP_KEY` chiffre les sessions et les secrets enregistrés dans les paramètres : le code secret du client Google, et le
jeton d’installation tant que l’administrateur n’existe pas. Quand elle change, tout le monde est déconnecté et les
liens déjà envoyés par courriel cessent de fonctionner. Si un code secret du client Google est enregistré, Omnia ne
peut plus le lire : toutes les pages affichent une erreur du serveur, et les commandes échouent avec « error occurred
while decoding column google_client_secret ».

1. Si vous avez encore l’ancienne clé, remettez-la dans `APP_KEY` et redémarrez Omnia. Il n’y a rien d’autre à faire.
2. Sinon, effacez les secrets illisibles dans la base de données, par exemple avec `psql` :

   ```sql
   UPDATE settings
   SET google_client_id = NULL, google_client_secret = NULL, google_domain = NULL, setup_token = NULL;
   ```

   Omnia fonctionne de nouveau, sans la connexion Google. Configurez-la de nouveau avec
   [Activer la connexion Google](google.md) et, si l’administrateur n’existe pas encore, obtenez un nouveau jeton
   d’installation avec `./omnia setup:token`.

Pour changer la clé volontairement, déplacez l’ancienne dans `APP_PREVIOUS_KEYS` en définissant la nouvelle : ce
qu’elle a chiffré reste lisible. Voir la [Référence du serveur](server-reference.md#variables-denvironnement).
