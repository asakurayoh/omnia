# Development environment

How to get Omnia running on a development machine (macOS or Linux, including WSL2).

Omnia is a [Laravel for Rust](https://laravel.com/rust/docs/0.x) application (Axum + Tokio backend) with an
Inertia + React + TypeScript + Tailwind frontend, using the
[shadcn Laravel starter kit](https://github.com/shadcn/laravel-starter-kits) (`rust-react`) for its UI components.

Everything runs in Docker: the Rust toolchain, Node.js, the Laravel CLI, PostgreSQL and a Traefik router. The host only
needs Git and Docker, and several checkouts (the main one and Git worktrees) can run at the same time.

> [!NOTE]
> Laravel for Rust is in beta. Releases before 1.0 may contain breaking changes.

## Prerequisites

| Tool | Version |
| --- | --- |
| Git | 2.31 or later |
| Docker + Docker Compose | Compose v2 (Docker Desktop, or Docker Engine on Linux) |
| Bash | any (`bin/dev` is a Bash script) |

On Windows, keep the project inside the WSL file system (e.g. `~/omnia`, not `/mnt/c/...`) and enable Docker Desktop's
WSL integration.

## Start

```sh
git clone <repository-url> omnia
cd omnia
bin/dev up
```

`bin/dev up` creates `.env` from `.env.example` with a new `APP_KEY` when there is none, starts the shared services,
then this checkout's app container, which installs the npm packages, runs the migrations and starts the web server, a
queue worker, the scheduler (`schedule:work`) and Vite. It prints the addresses:

```text
App:  http://omnia.localhost
Vite: http://vite.omnia.localhost
```

The first start compiles every dependency and takes a few minutes: follow it with `bin/dev logs`. On a fresh database,
every page leads to the setup page. Get its token with `bin/dev laravel setup:token`, then create the administrator; see
[First-run setup](setup.md).

`*.localhost` names point to your own machine in Chrome, Edge and Firefox (on Windows too), with no hosts file to edit.
Other tools may need `curl --resolve` or an entry in the hosts file.

### Ports

Traefik listens on `127.0.0.1:80`, and PostgreSQL is published on `127.0.0.1:5432` for database clients. If either port
is taken (DDEV's router uses 80, for instance), set another one in the main checkout's `.env`, then restart the shared
services with `bin/dev infra down && bin/dev infra up`:

```dotenv
OMNIA_HTTP_PORT=8800   # the app is then at http://omnia.localhost:8800
DB_FORWARD_PORT=5433
```

## Everyday commands

Run every tool through `bin/dev`, from anywhere inside a checkout. Commands it doesn't know run in that checkout's
container (or in a one-off container when the app is stopped):

```sh
bin/dev up                       # start this checkout's app and print its addresses
bin/dev down                     # stop it
bin/dev logs                     # follow the server, queue worker, scheduler and Vite output (codes appear here)
bin/dev url                      # print the addresses
bin/dev shell                    # a shell in the container
bin/dev psql                     # a SQL shell on this checkout's database

bin/dev laravel migrate          # any application command (route:list, setup:token, google:configure…)
bin/dev cargo test               # tests (filter by name: bin/dev cargo test posts)
bin/dev cargo fmt
bin/dev cargo clippy --all-targets
bin/dev npm run types:check
bin/dev npm run check            # or check:fix
bin/dev npm install <package>

bin/dev infra up                 # start / stop the shared PostgreSQL and Traefik
bin/dev infra down
```

Saving a file that `nodemon.json` watches (`src/`, the migrations, `Cargo.toml`, `.env`…) rebuilds and restarts the
server, queue worker and scheduler; frontend edits in `resources/` hot-reload through Vite.

Tests create numbered copies of the checkout's database (`omnia_1`, …), which stay between runs.

## Git worktrees

Each worktree is a separate checkout with its own container, address and database, and they all run at once:

```sh
git worktree add ../omnia-feature -b feature
cd ../omnia-feature
bin/dev up      # http://omnia-feature.omnia.localhost
```

On its first start, a worktree copies the main checkout's `.env` (so they share the same `APP_KEY`) and its Cargo build
cache, so dependencies don't compile again. Its database (`omnia_<worktree>_wt`) starts empty and is migrated
automatically.

Before removing a worktree, drop its databases and build cache:

```sh
bin/dev destroy
cd ../omnia && git worktree remove ../omnia-feature
```

Google sign-in redirects to the address of the checkout, so each one needs its redirect URI registered in the Google
OAuth client. Sign-in codes work everywhere: with `MAIL_MAILER=log`, they appear in `bin/dev logs`.

## How it works

| Piece | Where |
| --- | --- |
| `compose.yaml` | The `app` service of one checkout. Its Compose project is named after the checkout (`omnia`, `omnia-<worktree>`) |
| `docker/infra.yaml` | PostgreSQL 18 and Traefik, shared by every checkout (project `omnia-infra`, network `omnia`) |
| `docker/Dockerfile` | The `omnia-dev` image: Rust, rustfmt, clippy, Node.js 24 and the Laravel CLI |
| `bin/dev` | Computes the checkout's name, address and database, and wraps `docker compose` |

The checkout is mounted at the same path as on the host (with the main checkout's `.git`, so `git` works in worktrees
too), and the container runs as your user, so files it writes (`target/`, `node_modules/`, `public/hot`) belong to
you. Cargo's registry, build caches and npm's cache live in `~/.cache/omnia` on the host (also at the same path), so
the [framework documentation](#framework-documentation) path opens on the host too.

The container gets its `APP_URL`, `DATABASE_URL`, `SERVER_HOST` and Vite address from `bin/dev`, which take precedence
over `.env`.

## Disk space

- `bin/dev destroy` removes a worktree's build cache (`~/.cache/omnia/build/omnia-<worktree>`).
- `bin/dev cargo clean --workspace` cleans this checkout's own artifacts and keeps the compiled dependencies.
- Deleting `~/.cache/omnia` frees everything; the next start compiles again.
- `bin/dev infra down` keeps the databases; `docker volume rm omnia-infra_postgres-data` deletes them.
- A worktree removed without `bin/dev destroy` leaves its databases and build cache behind: drop them with
  `bin/dev psql` and delete its folder under `~/.cache/omnia/build`.

Traefik logs every request: if an address answers `404` while its app runs, `docker logs omnia-infra-traefik-1` shows
whether the router knew it.

## Framework documentation

The `laravel-rust` crate ships the Markdown documentation for the exact installed version. To find it:

```sh
bin/dev node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs
```

Online: <https://laravel.com/rust/docs/0.x>.
