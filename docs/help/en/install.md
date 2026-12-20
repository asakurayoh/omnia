---
section: installation
order: 1
permission: manage settings
---

# Install Omnia on a server

This guide puts Omnia on a server of your own, from the source code. At the end, Omnia answers at its address and waits
for its administrator.

## What you need

- A Linux server that keeps a process running, with a domain name and HTTPS in front of it (a reverse proxy such as
  Caddy or nginx, or your host's load balancer).
- PostgreSQL, with an empty database for Omnia.
- An account at [Resend](https://resend.com) to send emails, with your domain verified. Without it, Omnia works with
  Google sign-in only, set up from the server (see [Turn on Google sign-in](google.md#from-the-server)). See
  [Set up email delivery](email.md).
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

Then create a `.env` file in Omnia's folder with these settings. Omnia reads it on every start, including the commands
you run by hand:

```ini
APP_ENV=production
APP_DEBUG=false
APP_URL=https://omnia.example.com
APP_KEY=base64:…          # the key generated above
DATABASE_URL=postgres://omnia:secret@localhost:5432/omnia
SERVER_HOST=127.0.0.1
SERVER_PORT=8000
```

Keep `APP_KEY` safe and never change it: it encrypts the sessions and the secrets saved in the settings. Add the email
variables from [Set up email delivery](email.md). Every variable is described in the
[Server reference](server-reference.md#environment-variables).

## 4. Start it

1. Create the tables: `./omnia migrate --force`. Never run `./omnia db:seed`: it fills Omnia with demo data and a
   demo administrator, skipping setup.
2. Start the web server, `./omnia`, and a queue worker, `./omnia queue:work`, with your service manager (systemd, for
   instance), so they restart with the server. The worker sends the emails; without it, nobody gets a sign-in code.
3. Run the scheduler every minute, from cron:

   ```cron
   * * * * * cd /opt/omnia && ./omnia schedule:run >> /dev/null 2>&1
   ```

4. Point your reverse proxy at `127.0.0.1:8000`, and set `TRUSTED_PROXIES` to its address (`127.0.0.1` when it runs on
   the same server). Without it, every visitor seems to come from the proxy, and the limits on sign-in attempts would
   apply to everyone at once. If the proxy runs on another machine, also set `SERVER_HOST=0.0.0.0`.

Open Omnia's address: the setup page shows.

## 5. Create the administrator

1. On the server, in Omnia's folder, run `./omnia setup:token`. It prints a token like `4Q7P-K2ZD-9XWM`.
2. On the setup page, pick the language, enter the token and select **Continue**.
3. Enter the administrator's name and email address, then select **Finish setup**.

The administrator signs in with this address, by email code. Without email delivery, first set up Google from the
server (see [Turn on Google sign-in](google.md#from-the-server)). The [Getting started](getting-started.md) tutorial
walks through these first steps in detail.

## Update Omnia

1. Build the new version, as in step 1.
2. Replace the program and the `public/` and `resources/views/` folders. Keep `storage/`.
3. Run `./omnia migrate --force`, then restart the web server and the queue worker.
