---
section: installation
order: 1
permission: manage settings
---

# Installer Omnia sur un serveur

Ce guide installe Omnia sur votre propre serveur, à partir du code source. À la fin, Omnia tourne comme un service et
sa page de configuration attend l’administrateur.

## Ce qu’il vous faut

- Un serveur Linux avec systemd, un nom de domaine et un accès en HTTPS assuré par un proxy inverse, comme Caddy ou
  nginx, ou par l’équilibreur de charge de votre hébergeur. Les navigateurs exigent aussi HTTPS pour [installer Omnia
  sur un appareil](install-on-device.md).
- PostgreSQL 18 ou plus récent, avec une base de données vide qui appartient à l’utilisateur d’Omnia, et l’extension
  `pg_trgm` disponible. Elle vient avec PostgreSQL, parfois dans un paquet à part nommé `postgresql-contrib` ; Omnia
  l’active lui-même.
- Un compte chez [Resend](https://resend.com) pour envoyer les courriels, avec votre domaine vérifié (voir
  [Configurer l’envoi de courriels](email.md)). Sans lui, Omnia fonctionne avec la connexion Google seulement,
  configurée depuis le serveur (voir [Activer la connexion Google](google.md#depuis-le-serveur)).
- Pour compiler : Git, [Rust](https://rustup.rs) 1.99 ou plus récent et [Node.js](https://nodejs.org) 24 (24.11 ou
  plus récent), sur le serveur ou sur une autre machine de même architecture.

## 1. Compiler Omnia

```sh
git clone <repository-url> omnia
cd omnia
cargo build --release    # le programme : target/release/omnia
npm ci && npm run build  # l’interface, dans public/build/
```

La première compilation prend plusieurs minutes.

## 2. Le mettre en place

Sur le serveur, créez un dossier pour Omnia, comme `/opt/omnia`, et copiez-y :

- le programme, `target/release/omnia`;
- les dossiers `public/`, `resources/views/` et `storage/`.

Omnia doit être démarré depuis ce dossier. Ses migrations de base de données et ses pages d’aide sont intégrées au
programme.

## 3. Le configurer

Générez une clé de chiffrement :

```sh
./omnia key:generate --show
```

Puis créez un fichier `.env` dans le dossier d’Omnia avec ces réglages. Omnia le lit à chaque démarrage, y compris
pour les commandes que vous lancez à la main :

```ini
APP_ENV=production
APP_DEBUG=false
APP_URL=https://omnia.example.com
APP_KEY=base64:…          # la clé générée plus haut
DATABASE_URL=postgres://omnia:secret@localhost:5432/omnia
SERVER_HOST=127.0.0.1
SERVER_PORT=8000
TRUSTED_PROXIES=127.0.0.1 # l’adresse du proxy inverse
SESSION_DRIVER=database
CACHE_STORE=database
```

Gardez `APP_KEY` en lieu sûr et ne la changez jamais : elle chiffre les sessions et les secrets enregistrés dans les
paramètres.

`SESSION_DRIVER` et `CACHE_STORE` gardent les sessions et le cache dans la base de données. Sans elles, les sessions
vivent dans les témoins des navigateurs, où la copie d’un témoin fonctionne encore après la déconnexion de son
propriétaire. Et le cache, qui contient les codes de connexion et les limites de tentatives, vit dans la mémoire du
serveur Web et se perd à chaque redémarrage.

Ajoutez les variables de courriel de [Configurer l’envoi de courriels](email.md). Chaque variable est décrite dans la
[Référence du serveur](server-reference.md#variables-denvironnement).

Enfin, confiez le dossier à un utilisateur `omnia`, sous lequel Omnia tourne, et rendez `.env`, avec ses secrets,
lisible par lui seul :

```sh
sudo useradd --system --home-dir /opt/omnia --shell /usr/sbin/nologin omnia
sudo chown -R omnia: /opt/omnia
sudo chmod 600 /opt/omnia/.env
```

## 4. Le démarrer

1. Créez les tables : `sudo -u omnia ./omnia migrate --force`. Ne lancez jamais `./omnia db:seed` : la commande
   remplit Omnia de données de démonstration et d’un administrateur de démonstration, sans passer par la configuration.
2. Dirigez votre proxy inverse vers `127.0.0.1:8000`. Dans `TRUSTED_PROXIES`, gardez `127.0.0.1` si le proxy tourne sur
   le même serveur, ou inscrivez son adresse. Sans elle, tous les visiteurs semblent venir du proxy, et les limites de
   tentatives de connexion s’appliquent à tout le monde à la fois. Si le proxy tourne sur une autre machine, définissez
   aussi `SERVER_HOST=0.0.0.0`. Avec nginx, ajoutez `client_max_body_size 12m;` au bloc `server` d’Omnia : par défaut,
   il refuse les formulaires de plus de 1 Mo, et les images des items et des entités peuvent peser 10 Mo.
3. Démarrez le serveur Web : `sudo -u omnia ./omnia`. Ouvrez l’adresse d’Omnia : la page de configuration
   s’affiche. Si c’est plutôt la page **Diagnostic**, corrigez ce qu’elle indique, redémarrez le serveur si vous avez
   modifié `.env`, puis sélectionnez **Vérifier de nouveau** (voir
   [Omnia n’est pas encore prêt](troubleshooting.md#omnia-nest-pas-encore-prêt)). Arrêtez le serveur avec Ctrl+C.

## 5. Le faire tourner comme service

Omnia a besoin de trois processus en marche : le serveur Web, le processus de file d’attente, qui envoie les courriels,
et le planificateur, qui lance les nettoyages quotidiens et la mise à jour hebdomadaire de la table des ISBN (voir
[Processus](server-reference.md#processus)). Ces unités systemd les démarrent avec le serveur et les redémarrent quand
ils s’arrêtent, sous l’utilisateur `omnia`.

Le serveur Web, dans `/etc/systemd/system/omnia.service` :

```ini
[Unit]
Description=Omnia web server
After=network.target postgresql.service

[Service]
User=omnia
WorkingDirectory=/opt/omnia
ExecStart=/opt/omnia/omnia
Restart=always

[Install]
WantedBy=multi-user.target
```

Le processus de file d’attente, dans `/etc/systemd/system/omnia-worker.service` :

```ini
[Unit]
Description=Omnia queue worker
After=network.target postgresql.service

[Service]
User=omnia
WorkingDirectory=/opt/omnia
ExecStart=/opt/omnia/omnia queue:work
Restart=always

[Install]
WantedBy=multi-user.target
```

Le planificateur lance `schedule:run` toutes les minutes, avec une minuterie. Dans
`/etc/systemd/system/omnia-scheduler.service` :

```ini
[Unit]
Description=Omnia scheduled tasks

[Service]
Type=oneshot
User=omnia
WorkingDirectory=/opt/omnia
ExecStart=/opt/omnia/omnia schedule:run
```

Et dans `/etc/systemd/system/omnia-scheduler.timer` :

```ini
[Unit]
Description=Run Omnia's scheduled tasks every minute

[Timer]
OnCalendar=minutely
AccuracySec=1s

[Install]
WantedBy=timers.target
```

Puis démarrez-les tous :

```sh
sudo systemctl daemon-reload
sudo systemctl enable --now omnia omnia-worker omnia-scheduler.timer
```

Leur sortie va dans le journal de systemd (voir [Journaux du serveur](troubleshooting.md#journaux-du-serveur)).
Ouvrez l’adresse d’Omnia : la page de configuration s’affiche. Pour créer l’administrateur et vous connecter, suivez
[Premiers pas](getting-started.md).

## Mettre Omnia à jour

1. [Sauvegardez](backup.md) la base de données, les images et le fichier `.env`. Omnia exige PostgreSQL 18 ou plus
   récent : si le vôtre est plus ancien, mettez-le d’abord à niveau. Vérifiez aussi que la base de données appartient à
   l’utilisateur d’Omnia et que `pg_trgm` est disponible (voir [Ce qu’il vous faut](#ce-quil-vous-faut)).
2. Compilez la nouvelle version, comme à l’étape 1.
3. Arrêtez Omnia, puisque son programme ne peut pas être remplacé pendant qu’il tourne :
   `sudo systemctl stop omnia omnia-worker omnia-scheduler.timer omnia-scheduler.service`.
4. Remplacez le programme et les dossiers `public/` et `resources/views/`. Gardez `storage/`, qui contient les images,
   et `.env`. Rendez-les ensuite à l’utilisateur `omnia` : `sudo chown -R omnia: /opt/omnia`.
5. Mettez les tables à jour : `sudo -u omnia ./omnia migrate --force`. Une grande collection peut prendre une minute.
6. Corrigez les traits d’union dans les titres qui affichent un ISBN : `sudo -u omnia ./omnia isbn:update`. Si la
   commande échoue, faute d’accès à `www.isbn-international.org`, continuez : Omnia réessaie chaque semaine.
7. Refaites les images réduites, car une nouvelle version peut demander d’autres tailles :
   `sudo -u omnia ./omnia images:regenerate`. Beaucoup de grandes images peuvent prendre un bon moment. Si vous préférez
   ne pas attendre, lancez plutôt la commande après les étapes suivantes : d’ici là, une image ouverte en plus grand peut
   être floue.
8. Si votre proxy est nginx, vérifiez qu’il a le `client_max_body_size 12m;` de l’[étape 4](#4-le-démarrer), dont les
   images ont besoin.
9. Si votre fichier `.env` contient une ligne `APP_NAME`, supprimez-la : Omnia ne s’en sert plus pour son nom. Si
   `MAIL_FROM_NAME` l’utilise, comme `"${APP_NAME}"`, supprimez aussi cette ligne. Retirer `APP_NAME` déconnecte tout le
   monde une fois, et annule les codes de connexion déjà envoyés.
10. Redémarrez Omnia : `sudo systemctl start omnia omnia-worker omnia-scheduler.timer`.
