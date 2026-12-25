---
section: installation
order: 1
permission: manage settings
---

# Install Omnia on a server

This guide puts Omnia on a server of your own, from the source code. At the end, Omnia runs as a service and its setup
page waits for the administrator.

## What you need

- A Linux server with systemd, a domain name, and HTTPS through a reverse proxy, such as Caddy or nginx, or through
  your host’s load balancer. Browsers also need HTTPS to [install Omnia on a device](install-on-device.md).
- PostgreSQL 18 or later, with an empty database that belongs to Omnia’s user, and the `pg_trgm` extension available.
  It comes with PostgreSQL, sometimes in a separate package named `postgresql-contrib`; Omnia turns it on itself.
- An account at [Resend](https://resend.com) to send emails, with your domain verified (see
  [Set up email delivery](email.md)). Without it, Omnia works with Google sign-in only, set up from the server (see
  [Turn on Google sign-in](google.md#from-the-server)).
- To build: Git, [Rust](https://rustup.rs) 1.99 or later and [Node.js](https://nodejs.org) 24 (24.11 or later), on
  the server or on another machine of the same architecture.

## 1. Build Omnia

```sh
git clone <repository-url> omnia
cd omnia
cargo build --release    # the program: target/release/omnia
npm ci && npm run build  # the interface, in public/build/
```

The first build takes several minutes.

## 2. Put it in place

On the server, make a folder for Omnia, like `/opt/omnia`, and copy into it:

- the program, `target/release/omnia`;
- the folders `public/`, `resources/views/` and `storage/`.

Omnia must be started from this folder. Its database migrations and its help pages are inside the program.

## 3. Configure it

Generate an encryption key:

```sh
./omnia key:generate --show
```

Then create a `.env` file in Omnia’s folder with these settings. Omnia reads it on every start, including the commands
you run by hand:

```ini
APP_ENV=production
APP_DEBUG=false
APP_URL=https://omnia.example.com
APP_KEY=base64:…          # the key generated above
DATABASE_URL=postgres://omnia:secret@localhost:5432/omnia
SERVER_HOST=127.0.0.1
SERVER_PORT=8000
TRUSTED_PROXIES=127.0.0.1 # the reverse proxy's address
SESSION_DRIVER=database
CACHE_STORE=database
```

Keep `APP_KEY` safe and never change it: it encrypts the sessions and the secrets saved in the settings.

`SESSION_DRIVER` and `CACHE_STORE` keep the sessions and the cache in the database. Without them, the sessions live in
the browsers’ cookies, where a copy of a cookie keeps working after its owner signs out. And the cache, which holds the
sign-in codes and the limits on attempts, lives in the web server’s memory, lost at every restart.

Add the email variables from [Set up email delivery](email.md). Every variable is described in the
[Server reference](server-reference.md#environment-variables).

Last, give the folder to an `omnia` user, which Omnia runs as, and make `.env`, with its secrets, readable by it only:

```sh
sudo useradd --system --home-dir /opt/omnia --shell /usr/sbin/nologin omnia
sudo chown -R omnia: /opt/omnia
sudo chmod 600 /opt/omnia/.env
```

## 4. Start it

1. Create the tables: `sudo -u omnia ./omnia migrate --force`. Never run `./omnia db:seed`: it fills Omnia with demo
   data and a demo administrator, skipping setup.
2. Point your reverse proxy at `127.0.0.1:8000`. In `TRUSTED_PROXIES`, keep `127.0.0.1` when the proxy runs on the same
   server, or put its address. Without it, every visitor seems to come from the proxy, and the limits on sign-in
   attempts apply to everyone at once. If the proxy runs on another machine, also set `SERVER_HOST=0.0.0.0`. With nginx,
   add `client_max_body_size 12m;` to Omnia’s `server` block: by default, it refuses forms over 1 MB, and the images of
   the items and the entities can weigh 10 MB.
3. Start the web server: `sudo -u omnia ./omnia`. Open Omnia’s address: the setup page shows. If the
   **Diagnostics** page shows instead, fix what it lists, start the server again if you changed `.env`, then select
   **Check again** (see [Omnia isn’t ready yet](troubleshooting.md#omnia-isnt-ready-yet)). Stop the server with Ctrl+C.

## 5. Run it as services

Omnia needs three processes running: the web server, the queue worker, which sends the emails, and the scheduler, which
runs the daily cleanups and the weekly update of the ISBN table (see [Processes](server-reference.md#processes)). These
systemd units start them with the server and restart them when they stop, as the `omnia` user.

The web server, in `/etc/systemd/system/omnia.service`:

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

The queue worker, in `/etc/systemd/system/omnia-worker.service`:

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

The scheduler runs `schedule:run` every minute, with a timer. In `/etc/systemd/system/omnia-scheduler.service`:

```ini
[Unit]
Description=Omnia scheduled tasks

[Service]
Type=oneshot
User=omnia
WorkingDirectory=/opt/omnia
ExecStart=/opt/omnia/omnia schedule:run
```

And in `/etc/systemd/system/omnia-scheduler.timer`:

```ini
[Unit]
Description=Run Omnia's scheduled tasks every minute

[Timer]
OnCalendar=minutely
AccuracySec=1s

[Install]
WantedBy=timers.target
```

Then start them all:

```sh
sudo systemctl daemon-reload
sudo systemctl enable --now omnia omnia-worker omnia-scheduler.timer
```

Their output goes to the journal (see [Server logs](troubleshooting.md#server-logs)). Open Omnia’s address: the setup
page shows. To create the administrator and sign in, follow [Getting started](getting-started.md).

## Update Omnia

1. [Back up](backup.md) the database, the images and the `.env` file. Omnia needs PostgreSQL 18 or later: if yours is
   older, upgrade it first. Check too that the database belongs to Omnia’s user and that `pg_trgm` is available (see
   [What you need](#what-you-need)).
2. Build the new version, as in step 1.
3. Stop Omnia, since its program can’t be replaced while it runs:
   `sudo systemctl stop omnia omnia-worker omnia-scheduler.timer omnia-scheduler.service`.
4. Replace the program and the `public/` and `resources/views/` folders. Keep `storage/`, which holds the images, and
   `.env`. Then give them back to the `omnia` user: `sudo chown -R omnia: /opt/omnia`.
5. Update the tables: `sudo -u omnia ./omnia migrate --force`. A large collection can take a minute.
6. Correct the hyphens in the titles that show an ISBN: `sudo -u omnia ./omnia isbn:update`. If it fails, for lack of
   access to `www.isbn-international.org`, go on: Omnia tries again every week.
7. Make the reduced images again, since a new version can need other sizes: `sudo -u omnia ./omnia images:regenerate`. Many
   large images can take a while. If you would rather not wait, run it after the next steps instead: until it’s done, an
   image that you open in a larger size can be blurry.
8. If nginx is your proxy, check that it has the `client_max_body_size 12m;` of [step 4](#4-start-it), which
   images need.
9. If your `.env` file has an `APP_NAME` line, delete it: Omnia no longer uses it for its name. If `MAIL_FROM_NAME` uses
   it, like `"${APP_NAME}"`, delete that line too. Removing `APP_NAME` signs everyone out once, and drops the sign-in
   codes already sent.
10. Start Omnia again: `sudo systemctl start omnia omnia-worker omnia-scheduler.timer`.
