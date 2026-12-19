# Developer setup

How to get Omnia running on a development machine (macOS or Linux, including WSL2).

Omnia is a [Laravel for Rust](https://laravel.com/rust/docs/0.x) application (Axum + Tokio backend) with an
Inertia + React + TypeScript + Tailwind frontend, using the
[shadcn Laravel starter kit](https://github.com/shadcn/laravel-starter-kits) (`rust-react`) for its UI components.
PostgreSQL runs in Docker.

> [!NOTE]
> Laravel for Rust is in beta. Releases before 1.0 may contain breaking changes.

## Prerequisites

| Tool | Version | Notes |
| --- | --- | --- |
| Git | any recent | |
| Rust | 1.99 or later | Install with rustup, not with the distribution's package manager |
| Node.js | `^22.18`, `^24.11` or `>=26` | See `engines` in `package.json` |
| Docker + Docker Compose | Compose v2 | Runs PostgreSQL |
| Laravel CLI | 0.5 or later | Provides `laravel new`, `laravel dev`, `laravel migrate`… |

### Rust

Install rustup (it installs into `~/.cargo/bin` and does not touch a system Rust):

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
source ~/.cargo/env
rustc --version   # must be 1.99 or later
```

If rustup is already installed, run `rustup update`. Make sure `~/.cargo/bin` comes before `/usr/bin` in your `PATH`
(`which rustc` should print `~/.cargo/bin/rustc`).

### Laravel CLI

```sh
curl -fsSL https://laravel.com/install.sh | sh
source ~/.config/laravel-cli/env.sh   # or open a new terminal
laravel --version                     # must print "Laravel CLI …"
```

Laravel Herd and the older Composer-based installer also ship a `laravel` command. If `laravel --version` does not
start with `Laravel CLI`, run `which -a laravel` and fix your `PATH` so `~/.laravel/bin` comes first.

### Node.js

Use the Node.js version manager of your choice (nvm, fnm, mise…) to install a version matching `package.json`.

## Install the project

```sh
git clone <repository-url> omnia
cd omnia

laravel key:generate   # creates .env from .env.example and sets APP_KEY
npm install
```

## Database (PostgreSQL in Docker)

`compose.yaml` defines a `postgres` service (PostgreSQL 18, data kept in the `postgres-data` volume), matching the
database used in CI:

```sh
docker compose up -d --wait
laravel migrate
```

The default connection in `.env.example` is:

```dotenv
DB_CONNECTION=postgres
DATABASE_URL=postgres://postgres:password@127.0.0.1:5432/laravel
```

If port 5432 is already taken on your machine, start the container on another port and update `DATABASE_URL` to match:

```sh
DB_FORWARD_PORT=5433 docker compose up -d --wait
```

Useful commands:

```sh
docker compose ps                                  # status
docker compose exec postgres psql -U postgres laravel  # SQL shell
docker compose stop                                # stop (data kept)
docker compose down -v                             # remove container and data
```

## Run the application

```sh
laravel dev
```

This starts the web server (<http://127.0.0.1:8000>), a queue worker and Vite together, and rebuilds on changes to
`src/`, `Cargo.toml`, `Cargo.lock` and `.env`. The first run compiles every dependency and takes a few minutes.

On a fresh database, every page leads to the setup page. Get its token with `laravel setup:token`, then create the
administrator; see [First-run setup](setup.md).

### Windows with WSL2

Keep the project inside the WSL file system (e.g. `~/omnia`, not `/mnt/c/...`) and run `laravel dev` in a WSL terminal.
WSL forwards `localhost` to Windows, so open <http://localhost:8000> in your Windows browser. Docker Desktop with WSL
integration enabled provides the `docker` command inside WSL.

## Verify your setup

```sh
cargo test                   # needs the postgres container running
cargo fmt --check
cargo clippy --all-targets
npm run types:check
npm run check
```

Tests create numbered copies of the database (`laravel_1`, …), so the `postgres` user needs permission to create
databases (it has it in the Docker container).

### Old glibc (Ubuntu 20.04 and similar)

`npm run check` uses a native linter that needs glibc 2.34 or later. On older systems it fails with
`GLIBC_2.34 not found`. Run it in the optional Node container instead:

```sh
docker compose run --rm node npm run check
docker compose run --rm node npm run check:fix
docker compose run --rm node npm run types:check
```

`npm run types:check` has the same problem, hence the last line. Both commands also run directly if you point them at
the statically linked musl binary that npm installs alongside the glibc one:

```sh
export TSRS_BINARY="$PWD/node_modules/@tsrs/linux-x64-musl/tsrs"
npm run types:check && npm run check
```

## Build artifacts and disk space

`.cargo/config.toml` points Cargo's build directory at a cache shared by every Laravel for Rust application on the
machine (`~/.cargo/build/laravel-rust`), so dependencies compile only once.

- `cargo clean --workspace` cleans only this project's artifacts.
- `cargo clean` with no flags wipes the shared cache for **every** Laravel for Rust application.

See the framework's `development.md` guide for details.

## Working with Git worktrees

The shared build cache is what makes worktrees cheap: a new worktree reuses the dependencies already compiled and only
builds the application's own code. For each new worktree:

1. Copy `.env` from your main checkout (it is not tracked by Git), so every worktree shares the same `APP_KEY`.
2. Run `npm install`.
3. Share the same `postgres` container, or start a second one with its own `DB_FORWARD_PORT` and a matching
   `DATABASE_URL` if the branches need different schemas.

Paths are compiled into the binaries. If you move or rename a checkout and tests then fail with a missing `.env` or view,
run `cargo clean --workspace` and build again.

## Framework documentation

The `laravel-rust` crate ships the Markdown documentation for the exact installed version. To find it:

```sh
node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs
```

Online: <https://laravel.com/rust/docs/0.x>.
