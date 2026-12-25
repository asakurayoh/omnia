---
section: installation
order: 6
permission: manage settings
---

# Référence du serveur

Les commandes, les processus et les variables d’environnement d’un serveur Omnia. Pour en installer un, voir
[Installer Omnia sur un serveur](install.md).

## Commandes

Lancez-les dans le dossier d’Omnia, sous l’utilisateur `omnia` d’Omnia : `sudo -u omnia ./omnia <commande>`. Elles
s’affichent en anglais.

| Commande | Ce qu’elle fait |
| --- | --- |
| `setup:token` | Affiche le jeton de configuration, en le créant la première fois. Refuse de s’exécuter une fois l’administrateur créé, ou quand aucune clé ne peut plus lire le jeton |
| `setup:token --regenerate` | Remplace le jeton de configuration, même un jeton illisible |
| `google:configure` | Configure la connexion Google : affiche les étapes, puis demande l’ID client, le code secret et le domaine facultatif, et les vérifie auprès de Google |
| `google:configure --client-id=… --client-secret=… --domain=…` | La même chose, sans questions, pour les scripts |
| `google:disable` | Désactive la connexion Google, après une confirmation, même quand aucune clé ne peut plus lire le code secret |
| `google:disable --force` | La même chose, sans confirmation |
| `user:email <actuelle> <nouvelle>` | Donne la nouvelle adresse au compte qui utilise l’adresse actuelle, après une confirmation, pour une personne qui a perdu son courriel et ne peut plus se connecter. Délie son compte Google, le déconnecte partout et déconnecte ses assistants IA. Voir [Reprendre l’accès à Omnia](recover-access.md#une-personne-a-perdu-son-courriel-ou-son-compte-google) |
| `user:email <actuelle> <nouvelle> --force` | La même chose, sans confirmation |
| `images:regenerate` | Refait les images réduites que les pages affichent, à partir des originaux, par exemple après avoir [restauré une sauvegarde](backup.md#restaurer) qui ne les contient pas ou [mis Omnia à jour](install.md#mettre-omnia-à-jour). Peut s’exécuter pendant qu’Omnia est utilisé |
| `isbn:update` | Télécharge dès maintenant la table qui place les traits d’union des ISBN, sans attendre le passage hebdomadaire du planificateur. Quand elle a changé, corrige les titres qui affichent un ISBN |
| `migrate --force` | Met à jour les tables de la base de données, après une installation ou une mise à jour |
| `key:generate --show` | Affiche une nouvelle clé de chiffrement, pour `APP_KEY` |
| `queue:work` | Lance le processus de file d’attente, qui envoie les courriels |
| `schedule:run` | Exécute les tâches planifiées dues; à lancer toutes les minutes |
| `schedule:list` | Liste les tâches planifiées |
| `activitylog:clean --force` | Supprime dès maintenant toutes les entrées du journal d’activité de plus d’un an. Contrairement au passage quotidien du planificateur, elle supprime aussi les anciennes modifications dans l’historique des items et des entités qui existent encore. `--days=30` ne garde que les 30 derniers jours |
| `activitylog:clean <journal> --force` | La même chose, pour un seul journal, ce qui épargne les historiques : `security`, `users`, `settings`, `item_types` ou `entity_types` |

`google:configure`, `google:disable` et `user:email` se terminent avec le statut `1` quand rien n’a été enregistré ou
que la confirmation a été refusée. `setup:token` se termine avec le statut `1` une fois l’administrateur créé, ou quand
elle ne peut pas lire le jeton, ce que `--regenerate` corrige. `images:regenerate` se termine avec le statut `1` quand
un original est absent ou illisible : elle nomme l’item, l’entité ou l’utilisateur et le fichier, garde les images
réduites déjà là, et continue avec les autres. `isbn:update` se termine avec le statut `1` quand la table ne peut pas
être téléchargée, ou quand Omnia refuse le fichier : il garde celle qu’il a.

Ne lancez jamais `db:seed` sur un serveur : la commande remplit Omnia de données de démonstration et d’un
administrateur de démonstration, sans passer par la configuration. Elle sert au développement seulement.

## Processus

| Processus | Commande | Pourquoi |
| --- | --- | --- |
| Serveur Web | `./omnia` | Sert l’application. Télécharge depuis `gravatar.com`, en HTTPS et sans proxy, la photo des utilisateurs qui ont [choisi leur Gravatar](profile.md#utiliser-son-gravatar); sans accès à ce site, ils voient l’icône d’utilisateur |
| Processus de file d’attente | `./omnia queue:work` | Envoie les courriels : codes de connexion et changements d’adresse |
| Planificateur | `./omnia schedule:run`, toutes les minutes, avec une minuterie systemd ou cron | Supprime chaque jour les demandes de changement de courriel expirées, les images envoyées pour une galerie depuis plus d’une journée sans être enregistrées, et les entrées du journal d’activité de plus d’un an, sauf celles des items et des entités qui existent encore. Déconnecte, toutes les heures, les assistants IA inutilisés depuis 90 jours, et supprime les images qu’ils ont préparées sans les ajouter. Télécharge chaque semaine la table qui place les traits d’union des ISBN, depuis `www.isbn-international.org`; sans accès à ce site, Omnia garde la table qu’il a |

## Variables d’environnement

Définissez-les dans l’environnement des processus d’Omnia, ou dans un fichier `.env` dans son dossier. L’environnement
l’emporte sur le fichier.

| Variable | Obligatoire | Description |
| --- | --- | --- |
| `APP_ENV` | Oui | `production` |
| `APP_DEBUG` | Oui | `false`, pour que les erreurs ne montrent pas leurs détails aux visiteurs |
| `APP_URL` | Oui | L’adresse publique d’Omnia, comme `https://omnia.example.com`. L’URI de redirection de Google et l’adresse à donner aux assistants IA en découlent. Un assistant sur Internet, comme claude.ai, doit pouvoir la joindre de là, en HTTPS. Pour connecter n’importe quel assistant, le serveur doit lui-même joindre Internet en HTTPS, sans proxy |
| `APP_KEY` | Oui | Chiffre les sessions et les secrets enregistrés dans les paramètres. Ne la changez jamais sans inscrire l’ancienne dans `APP_PREVIOUS_KEYS` |
| `APP_PREVIOUS_KEYS` | Non | Les anciennes valeurs d’`APP_KEY`, séparées par des virgules, encore acceptées pour lire ce qu’elles ont chiffré |
| `DATABASE_URL` | Oui | La base de données PostgreSQL, comme `postgres://user:password@host:5432/omnia` |
| `LOG_CHANNEL` | Non | Où vont les journaux : `stderr` par défaut; `stderr,daily` écrit aussi un fichier par jour dans `storage/logs/` |
| `LOG_LEVEL` | Non | Les messages les moins importants consignés : `info` par défaut, `debug` pour en voir plus, `warn` ou `error` pour en voir moins. `error` laisse de côté les connexions refusées. `info,rmcp=warn` laisse de côté les lignes écrites pour chaque message d’un assistant IA |
| `FILESYSTEM_DISK` | Non | Où vont les images des items, des entités et des profils des utilisateurs : `local` par défaut, dans `storage/app/private/`, que seul Omnia sert, celle d’un item à son propriétaire, celle d’une entité aux utilisateurs connectés, celle d’un profil à son utilisateur. Ne la définissez pas : `public` les ouvrirait à quiconque a leur adresse |
| `SESSION_DRIVER` | Oui | `database`, pour que se déconnecter ferme la session sur le serveur. Sans elle, les sessions vivent dans les témoins des navigateurs, et la copie d’un témoin fonctionne encore après la déconnexion de son propriétaire |
| `CACHE_STORE` | Oui | `database`, pour que les codes de connexion et les limites de tentatives survivent à un redémarrage. Sans elle, ils vivent dans la mémoire du serveur Web |
| `SERVER_HOST`, `SERVER_PORT` | Non | Où le serveur Web écoute; `127.0.0.1` et `8000` par défaut |
| `TRUSTED_PROXIES` | Derrière un proxy | Les adresses ou réseaux du proxy inverse ou de l’équilibreur de charge, séparés par des virgules, comme `10.0.0.0/8`, ou `*` |
| `MAIL_MAILER` | Pour le courriel | `resend` |
| `RESEND_API_KEY` | Pour le courriel | La clé d’API Resend |
| `MAIL_FROM_ADDRESS`, `MAIL_FROM_NAME` | Pour le courriel | L’expéditeur des courriels d’Omnia; l’adresse doit appartenir à un domaine vérifié chez Resend. Le nom est `Omnia` par défaut |
| `HONEYPOT_ENABLED` | Non | `false` désactive le piège qui écarte les robots des formulaires de code de connexion |

La connexion Google n’est pas une variable d’environnement : elle est enregistrée dans les [paramètres](settings.md).
