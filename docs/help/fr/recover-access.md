---
section: installation
order: 4
permission: manage settings
---

# Reprendre l’accès à Omnia

Voici les moyens de reprendre l’accès quand personne ne peut se connecter, quand la connexion Google ne fonctionne
plus ou quand une personne a perdu son courriel, et les solutions pour un jeton de configuration divulgué ou une clé de
chiffrement perdue. Ils demandent tous la ligne de commande du serveur, dans le dossier d’Omnia.

## Personne ne peut se connecter

La page de connexion indique **La connexion n’est pas configurée** quand ni les codes par courriel ni Google ne
fonctionnent. Au choix :

- configurez l’envoi de courriels : voir [Configurer l’envoi de courriels](email.md);
- configurez la connexion Google depuis le serveur, avec `sudo -u omnia ./omnia google:configure` : voir
  [Activer la connexion Google](google.md#depuis-le-serveur).

## La connexion Google ne fonctionne plus

Si la connexion Google échoue pour tout le monde (le client a été supprimé chez Google, par exemple) et que l’envoi de
courriels fonctionne, désactivez Google pour que les utilisateurs se connectent par code :

```sh
sudo -u omnia ./omnia google:disable
```

La commande demande une confirmation. Configurez ensuite Google de nouveau avec
[Activer la connexion Google](google.md).

## Une personne a perdu son courriel ou son compte Google

On se connecte avec son adresse courriel, par code ou avec le compte Google de cette adresse. Une personne qui a perdu
ces deux accès (une boîte de courriel fermée à son départ d’une entreprise, et son compte Google supprimé avec elle) ne
peut plus se connecter, ni confirmer une nouvelle adresse depuis son profil. Si c’est le seul administrateur, personne
ne peut non plus l’aider depuis Omnia. Donnez à son compte une adresse qu’elle peut lire :

```sh
sudo -u omnia ./omnia user:email ancienne@example.com nouvelle@example.com
```

La commande nomme le compte et demande une confirmation. Ensuite :

- le compte se connecte avec la nouvelle adresse, par code ou avec le compte Google de cette adresse;
- son compte Google est délié, il est déconnecté partout, et ses assistants IA sont déconnectés;
- les liens déjà envoyés par courriel pour ce compte cessent de fonctionner, y compris les liens
  **Ce n’était pas moi** envoyés à l’ancienne adresse.

Rien ne change quand aucun compte n’utilise la première adresse, que la seconde n’est pas une adresse courriel valide
ou qu’un compte l’utilise déjà, celui-ci compris. Le journal d’activité consigne le changement, par **[Console]**.
Dites à la personne de se connecter avec la nouvelle adresse.

## Le jeton de configuration a été divulgué

Avant la création de l’administrateur, quiconque a le jeton de configuration peut s’approprier Omnia. S’il a été
divulgué, remplacez-le :

```sh
sudo -u omnia ./omnia setup:token --regenerate
```

L’ancien jeton cesse aussitôt de fonctionner. Une fois l’administrateur créé, la page de configuration disparaît et la
commande refuse de s’exécuter.

## La clé de chiffrement a été perdue ou changée

`APP_KEY` chiffre les sessions et les secrets enregistrés dans les paramètres : le code secret du client Google, et le
jeton de configuration tant que l’administrateur n’existe pas. Quand elle change, tout le monde est déconnecté et les
liens déjà envoyés par courriel cessent de fonctionner. Si un secret est enregistré, Omnia ne peut plus le lire :

- avant la configuration, toutes les pages mènent à la page **Diagnostic**, qui l’indique (voir
  [Omnia n’est pas encore prêt](troubleshooting.md#omnia-nest-pas-encore-prêt));
- après la configuration, toutes les pages affichent une erreur du serveur, et les
  [journaux du serveur](troubleshooting.md#journaux-du-serveur) nomment la colonne, comme « error occurred while
  decoding column google_client_secret ».

1. Si vous avez encore l’ancienne clé, remettez-la dans `APP_KEY` et redémarrez Omnia. Il n’y a rien d’autre à faire.
2. Sinon, effacez le client Google, dont Omnia ne peut plus lire le code secret :

   ```sh
   sudo -u omnia ./omnia google:disable --force
   ```

   Si la connexion Google n’était pas configurée, la commande l’indique et ne change rien.

3. Si l’administrateur n’existe pas encore, remplacez aussi le jeton de configuration :

   ```sh
   sudo -u omnia ./omnia setup:token --regenerate
   ```

   La commande affiche le nouveau jeton, à saisir sur la page de configuration. Tant que vous ne l’avez pas lancée,
   toutes les pages mènent encore à la page **Diagnostic**. Sans `--regenerate`,
   `setup:token` refuse d’afficher un jeton qu’elle ne peut pas lire.

Omnia fonctionne de nouveau, sans la connexion Google : configurez-la de nouveau avec
[Activer la connexion Google](google.md). D’ici là, les utilisateurs se connectent avec un code reçu par courriel, si
l’envoi des courriels est configuré; sinon, voir [Personne ne peut se connecter](#personne-ne-peut-se-connecter).

Pour changer la clé volontairement, déplacez l’ancienne dans `APP_PREVIOUS_KEYS` en définissant la nouvelle : ce
qu’elle a chiffré reste lisible. Voir la [Référence du serveur](server-reference.md#variables-denvironnement).
