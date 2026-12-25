---
section: installation
order: 3
permission: manage settings
---

# Sauvegarder et restaurer

Un Omnia tient en trois endroits : sa base de données PostgreSQL et, dans son dossier, ses images et le fichier `.env`.
Sauvegardez les trois, et vous pourrez reconstruire Omnia sur n’importe quel serveur.

- **La base de données** contient les utilisateurs, les paramètres, les types d’items et leurs items, les types
  d’entités et leurs entités, et le journal d’activité.
- **Les images** des items, des entités et des profils des utilisateurs, celles des galeries comprises, sont des
  fichiers, dans `storage/app/private/images/`.
- **Le fichier `.env`** contient les réglages du serveur, surtout `APP_KEY`. Sans cette clé, Omnia ne peut plus lire les
  secrets enregistrés dans les paramètres, comme le code secret du client Google, et tout le monde est déconnecté.

Vous n’avez pas besoin du programme, ni de `public/` ou de `resources/views/` : compilez-les de nouveau à partir du
code source (voir [Installer Omnia sur un serveur](install.md#1-compiler-omnia)). Rien d’autre dans `storage/`
n’a besoin d’être sauvegardé.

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

## Sauvegarder les images

Copiez leur dossier juste après la base de données, en tant qu’utilisateur qui peut le lire :

```sh
sudo tar --create --gzip --file=/var/backups/omnia-images-$(date +%F).tar.gz --directory=/opt/omnia/storage/app/private images
```

Lancez la commande aussi souvent que la sauvegarde de la base de données, après elle. Le dossier existe dès qu’un item,
une entité ou un utilisateur a eu une image. Les originaux peuvent contenir le lieu où une photo a été prise : protégez
cette copie autant que celle de la base de données.

Seuls les originaux sont nécessaires : Omnia peut refaire les images réduites, `128.webp`, `256.webp`, `384.webp` et
`1280.webp`. Pour les laisser de côté, ajoutez
`--exclude=128.webp --exclude=256.webp --exclude=384.webp --exclude=1280.webp` avant `images`.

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

4. Remettez les images en place, puis donnez-les à l’utilisateur `omnia` :

   ```sh
   sudo mkdir -p /opt/omnia/storage/app/private
   sudo tar --extract --gzip --file=omnia-images-2026-12-20.tar.gz --directory=/opt/omnia/storage/app/private
   sudo chown -R omnia: /opt/omnia/storage
   ```

   Sans elles, tout le reste est là, mais les images ne s’affichent pas.

5. Mettez les tables à jour : `sudo -u omnia ./omnia migrate --force`. Si le programme est plus récent que la
   sauvegarde, la commande met les tables à jour; sinon, elle ne change rien.
6. Si la copie des images ne contient que les originaux, refaites les images réduites :
   `sudo -u omnia ./omnia images:regenerate`. La commande nomme les items, les entités et les utilisateurs dont
   l’original est absent ou illisible.
7. Démarrez Omnia : `sudo systemctl start omnia omnia-worker omnia-scheduler.timer`. Sur un nouveau serveur, créez
   d’abord ses unités, comme dans [Le faire tourner comme service](install.md#5-le-faire-tourner-comme-service).
