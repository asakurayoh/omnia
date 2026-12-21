---
section: installation
order: 3
permission: manage settings
---

# Sauvegarder et restaurer

Un Omnia tient en deux endroits : sa base de données PostgreSQL et le fichier `.env` de son dossier. Sauvegardez les
deux, et vous pourrez reconstruire Omnia sur n’importe quel serveur.

- **La base de données** contient les utilisateurs, les paramètres, les types d’items et leurs items, les types
  d’entités et leurs entités, et le journal d’activité.
- **Le fichier `.env`** contient les réglages du serveur, surtout `APP_KEY`. Sans cette clé, Omnia ne peut plus lire
  les secrets enregistrés dans les paramètres, comme le code secret du client Google, et tout le monde est déconnecté.

Vous n’avez pas besoin du programme, ni de `public/` ou de `resources/views/` : compilez-les de nouveau à partir du
code source (voir [Installer Omnia sur un serveur](install.md#1-compiler-omnia)). `storage/` ne contient aucune donnée
à sauvegarder.

## Sauvegarder la base de données

Gardez le mot de passe de la base de données hors de la ligne de commande, où `ps` le montre à tous les utilisateurs
du serveur. Inscrivez-le plutôt dans un fichier `~/.pgpass`, dans le dossier personnel de l’utilisateur qui lance la
sauvegarde, sous la forme `hôte:port:base:utilisateur:mot de passe` :

```text
localhost:5432:omnia:omnia:secret
```

Rendez le fichier lisible par cet utilisateur seulement, `chmod 600 ~/.pgpass`, puis lancez `pg_dump` avec l’hôte,
l’utilisateur et la base de `DATABASE_URL` :

```sh
pg_dump --format=custom --host=localhost --username=omnia --file=omnia-$(date +%F).dump omnia
```

La commande fonctionne pendant qu’Omnia tourne. Lancez-la tous les jours et copiez les fichiers sur une autre
machine. Dans une crontab, écrivez chaque `%` sous la forme `\%`, car cron lit `%` comme un saut de ligne :

```cron
0 3 * * * pg_dump --format=custom --host=localhost --username=omnia --file=/var/backups/omnia-$(date +\%F).dump omnia
```

Une sauvegarde contient des renseignements personnels, les noms et adresses courriel des utilisateurs et les adresses
IP du journal d’activité, ainsi que les secrets chiffrés des paramètres : protégez-la autant que le serveur.

## Sauvegarder le fichier .env

Copiez le fichier `.env` du dossier d’Omnia, et copiez-le de nouveau après chaque modification. Il contient
`APP_KEY`, le mot de passe de la base de données et la clé d’API Resend : gardez la copie aussi bien protégée que le
serveur, séparément des sauvegardes de la base de données.

Si vous avez perdu `APP_KEY`, voir
[Reprendre l’accès à Omnia](recover-access.md#la-clé-de-chiffrement-a-été-perdue-ou-changée).

## Restaurer

1. Mettez Omnia en place, comme aux étapes 1 à 3 d’[Installer Omnia sur un serveur](install.md), dans la version de
   la sauvegarde ou une plus récente. À l’étape 3, remettez le fichier `.env` sauvegardé au lieu d’en écrire un; si
   la base de données a changé d’endroit, modifiez `DATABASE_URL`.
2. Arrêtez Omnia, s’il tourne :
   `sudo systemctl stop omnia omnia-worker omnia-scheduler.timer omnia-scheduler.service`.
3. Restaurez la sauvegarde dans une base de données vide. Si la base existe déjà, avec ses tables, recréez-la
   d’abord vide, comme administrateur de PostgreSQL, sur le serveur de la base de données :

   ```sh
   sudo -u postgres dropdb omnia
   sudo -u postgres createdb --owner=omnia omnia
   ```

   Puis restaurez la sauvegarde :

   ```sh
   pg_restore --no-owner --host=localhost --username=omnia --dbname=omnia omnia-2026-12-20.dump
   ```

   Pour une sauvegarde en SQL brut, faite par `pg_dump` sans `--format=custom`, utilisez plutôt
   `psql --host=localhost --username=omnia --dbname=omnia --file=omnia.sql`.

4. Mettez les tables à jour : `sudo -u omnia ./omnia migrate --force`. Si le programme est plus récent que la
   sauvegarde, la commande met les tables à jour; sinon, elle ne change rien.
5. Démarrez Omnia : `sudo systemctl start omnia omnia-worker omnia-scheduler.timer`. Sur un nouveau serveur, créez
   d’abord ses unités, comme dans [Le faire tourner comme service](install.md#5-le-faire-tourner-comme-service).
