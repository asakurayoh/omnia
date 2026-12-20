---
section: installation
order: 1
permission: manage settings
---

# Installer Omnia sur un serveur

Ce guide installe Omnia sur votre propre serveur, à partir du code source. À la fin, Omnia répond à son adresse et
attend son administrateur.

## Ce qu’il faut

- Un serveur Linux qui garde un processus en marche, avec un nom de domaine et HTTPS devant (un proxy inverse comme
  Caddy ou nginx, ou l’équilibreur de charge de votre hébergeur).
- PostgreSQL, avec une base de données vide pour Omnia.
- Un compte chez [Resend](https://resend.com) pour envoyer les courriels, avec votre domaine vérifié. Sans lui, Omnia
  fonctionne avec la connexion Google seulement, configurée depuis le serveur (voir
  [Activer la connexion Google](google.md#depuis-le-serveur)). Voir [Configurer l’envoi de courriels](email.md).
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
```

Gardez `APP_KEY` en lieu sûr et ne la changez jamais : elle chiffre les sessions et les secrets enregistrés dans les
paramètres. Ajoutez les variables de courriel de [Configurer l’envoi de courriels](email.md). Chaque variable est
décrite dans la [Référence du serveur](server-reference.md#variables-denvironnement).

## 4. Le démarrer

1. Créez les tables : `./omnia migrate --force`. Ne lancez jamais `./omnia db:seed` : la commande remplit Omnia de
   données de démonstration et d’un administrateur de démonstration, sans passer par la configuration.
2. Démarrez le serveur Web, `./omnia`, et un traitement de file d’attente, `./omnia queue:work`, avec votre
   gestionnaire de services (systemd, par exemple), pour qu’ils redémarrent avec le serveur. Le traitement de file
   d’attente envoie les courriels : sans lui, personne ne reçoit de code de connexion.
3. Lancez le planificateur chaque minute, avec cron :

   ```cron
   * * * * * cd /opt/omnia && ./omnia schedule:run >> /dev/null 2>&1
   ```

4. Dirigez votre proxy inverse vers `127.0.0.1:8000`, et inscrivez son adresse dans `TRUSTED_PROXIES` (`127.0.0.1`
   s’il tourne sur le même serveur). Sans elle, tous les visiteurs semblent venir du proxy, et les limites de
   tentatives de connexion s’appliqueraient à tout le monde à la fois. Si le proxy tourne sur une autre machine,
   définissez aussi `SERVER_HOST=0.0.0.0`.

Ouvrez l’adresse d’Omnia : la page de configuration s’affiche.

## 5. Créer l’administrateur

1. Sur le serveur, dans le dossier d’Omnia, lancez `./omnia setup:token`. La commande affiche un jeton comme
   `4Q7P-K2ZD-9XWM`.
2. Sur la page de configuration, choisissez la langue, saisissez le jeton et sélectionnez **Continuer**.
3. Saisissez le nom et l’adresse courriel de l’administrateur, puis sélectionnez **Terminer la configuration**.

L’administrateur se connecte avec cette adresse, par code courriel. Sans envoi de courriels, configurez d’abord
Google depuis le serveur (voir [Activer la connexion Google](google.md#depuis-le-serveur)). Le tutoriel
[Premiers pas](getting-started.md) détaille ces premières étapes.

## Mettre Omnia à jour

1. Compilez la nouvelle version, comme à l’étape 1.
2. Remplacez le programme et les dossiers `public/` et `resources/views/`. Gardez `storage/`.
3. Lancez `./omnia migrate --force`, puis redémarrez le serveur Web et le traitement de file d’attente.
