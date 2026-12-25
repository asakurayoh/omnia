---
section: installation
order: 3
permission: manage settings
---

# Back up and restore

An Omnia lives in three places: its PostgreSQL database, the images of the items and the entities, and the `.env` file.
The last two are in its folder. Back up all three, and you can rebuild Omnia on any server.

- **The database** holds the users, the settings, the item types and their items, the entity types and their entities,
  and the activity log.
- **The images** of the items and the entities, those of their galleries included, are files, in
  `storage/app/private/images/`.
- **The `.env` file** holds the server’s settings, above all `APP_KEY`. Without that key, Omnia can’t read the secrets
  saved in the settings, like the Google client secret, and everyone is signed out.

You don’t need the program, `public/` or `resources/views/`: build them again from the source code (see
[Install Omnia on a server](install.md#1-build-omnia)). Nothing else in `storage/` needs a backup.

## Back up the database

Keep the database password off the command line, where `ps` shows it to every user of the server. Put it instead in
a `~/.pgpass` file, in the home of the user who runs the backup, as `host:port:database:user:password`:

```text
localhost:5432:omnia:omnia:secret
```

Make the file readable by that user only, `chmod 600 ~/.pgpass`, then run `pg_dump` with the host, user and database
of `DATABASE_URL`:

```sh
pg_dump --format=custom --host=localhost --username=omnia --file=omnia-$(date +%F).dump omnia
```

It works while Omnia runs. Run it every day and copy the files to another machine. In a crontab, escape each `%` as
`\%`, since cron reads `%` as a line break:

```cron
0 3 * * * pg_dump --format=custom --host=localhost --username=omnia --file=/var/backups/omnia-$(date +\%F).dump omnia
```

A backup holds personal data, the names and email addresses of the users and the IP addresses of the activity log,
and the encrypted secrets of the settings: store it as protected as the server.

## Back up the images

Copy their folder right after the database, as a user who can read it:

```sh
sudo tar --create --gzip --file=/var/backups/omnia-images-$(date +%F).tar.gz --directory=/opt/omnia/storage/app/private images
```

Run it as often as the database’s backup, after it. The folder exists once an item or an entity has had an image. The
originals may hold the place where a photo was taken: protect this copy as well as the database’s.

Only the originals are needed: Omnia can make the reduced images, `128.webp`, `256.webp`, `384.webp` and `1280.webp`,
again. To leave them out, add `--exclude=128.webp --exclude=256.webp --exclude=384.webp --exclude=1280.webp` before
`images`.

## Back up the .env file

Copy `.env` from Omnia’s folder, and copy it again after each change. It holds `APP_KEY`, the database password and
the Resend API key: keep the copy as safe as the server, apart from the database backups.

If you lost `APP_KEY`, see [Get back into Omnia](recover-access.md#the-encryption-key-was-lost-or-changed).

## Restore

1. Put Omnia in place, as in steps 1 to 3 of [Install Omnia on a server](install.md), with the version of the backup
   or a newer one. In step 3, put back the backed-up `.env` instead of writing one; if the database moved, change
   `DATABASE_URL`.
2. Stop Omnia, if it runs:
   `sudo systemctl stop omnia omnia-worker omnia-scheduler.timer omnia-scheduler.service`.
3. Restore the backup into an empty database. If the database already exists, with its tables, first recreate it
   empty, as PostgreSQL's administrator, on the database server:

   ```sh
   sudo -u postgres dropdb omnia
   sudo -u postgres createdb --owner=omnia omnia
   ```

   Then restore the backup:

   ```sh
   pg_restore --no-owner --host=localhost --username=omnia --dbname=omnia omnia-2026-12-20.dump
   ```

   For a plain SQL backup, made by `pg_dump` without `--format=custom`, use
   `psql --host=localhost --username=omnia --dbname=omnia --file=omnia.sql` instead.

4. Put the images back, then give them to the `omnia` user:

   ```sh
   sudo mkdir -p /opt/omnia/storage/app/private
   sudo tar --extract --gzip --file=omnia-images-2026-12-20.tar.gz --directory=/opt/omnia/storage/app/private
   sudo chown -R omnia: /opt/omnia/storage
   ```

   Without them, the items and the entities keep everything else, but their images don’t show.

5. Update the tables: `sudo -u omnia ./omnia migrate --force`. When the program is newer than the backup, it brings
   the tables up to date; otherwise, it changes nothing.
6. If the copy of the images holds only the originals, make the reduced images again:
   `sudo -u omnia ./omnia images:regenerate`. It names the items and the entities whose original is missing or can’t be
   read.
7. Start Omnia: `sudo systemctl start omnia omnia-worker omnia-scheduler.timer`. On a new server, first create its
   units, as in [Run it as services](install.md#5-run-it-as-services).
