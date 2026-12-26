# Development environment

How to get Omnia running on a development machine (macOS or Linux, including WSL2).

Omnia is a [Laravel for Rust](https://laravel.com/rust/docs/0.x) application (Axum + Tokio backend) with an
Inertia + React + TypeScript + Tailwind frontend, using the
[shadcn Laravel starter kit](https://github.com/shadcn/laravel-starter-kits) (`rust-react`) for its UI components.

Everything runs in [DDEV](https://ddev.com): the Rust toolchain, Node.js, the Laravel CLI, PostgreSQL and Mailpit. The
host only needs Git, Docker and DDEV (plus a few tools to record [pull request evidence](pull-request-evidence.md)
and [issue mockups](issues.md#add-mockups)), and several checkouts (the main one and Git worktrees) can run at the
same time.

> [!NOTE]
> Laravel for Rust is in beta. Releases before 1.0 may contain breaking changes.

## Prerequisites

| Tool | Version |
| --- | --- |
| Git | 2.40 or later |
| Docker | Docker Desktop, or Docker Engine on Linux |
| [DDEV](https://ddev.readthedocs.io/en/stable/users/install/) | 1.25 or later, with `mkcert -install` done once for HTTPS |

Recording [pull request evidence](pull-request-evidence.md#set-up-a-machine) also needs Node.js, the GitHub CLI and
ffmpeg on the host. Making [issue mockups](issues.md#add-mockups) also needs Python with Pillow.

On Windows, keep the project inside the WSL file system (e.g. `~/omnia`, not `/mnt/c/...`) and enable Docker Desktop's
WSL integration.

## Start

```sh
git clone <repository-url> omnia
cd omnia
ddev start
```

`ddev start` creates `.env` from `.env.example` with a new `APP_KEY` when there is none, then starts the project's web
and database containers. The web container installs the npm packages, runs the migrations and starts the web server, a
queue worker, the scheduler and Vite. The app is at <https://omnia.ddev.site>, named after the checkout's folder.

The first start builds the web image and compiles every dependency, which takes a few minutes: follow it with
`ddev logs -f`. On a fresh database, every page leads to the setup page. Get its token with
`ddev laravel setup:token`, then create the administrator; see [First-run setup](setup.md). The setup and sign-in
pages show the production commands (`sudo -u omnia ./omnia …`); in DDEV, run `ddev laravel setup:token` or
`ddev laravel google:configure` instead, or use the [dev toolbar](dev-toolbar.md).

## Everyday commands

Run every tool through `ddev`, from anywhere inside a checkout:

```sh
ddev start                       # start this checkout
ddev stop                        # stop it
ddev logs -f                     # follow the server, queue worker, scheduler and Vite output
ddev describe                    # its addresses (app, Vite, Mailpit) and database
ddev launch                      # open the app in the browser
ddev ssh                         # a shell in the web container
ddev psql                        # a SQL shell on this checkout's database

ddev laravel migrate             # any application command (route:list, setup:token, google:configure…)
ddev check                       # every check to pass before a commit, without changing a file
ddev cargo test                  # tests (filter by name: ddev cargo test posts)
ddev cargo fmt
ddev cargo clippy --all-targets
ddev npm test                    # frontend unit tests (Vitest)
ddev npm run types:check
ddev npm run check               # or check:fix
ddev npm install <package>
ddev exec <command>              # anything else, in the web container
```

Saving a file in `src/`, `docs/help/`, `Cargo.toml`, `Cargo.lock` or `.env` rebuilds and restarts the server, queue
worker and scheduler; frontend edits in `resources/` hot-reload through Vite.

Tests create numbered copies of the checkout's database (`db_1`, …), which stay between runs. Those that need two
connections at once, which can't share a test's transaction, have a database of their own (`db_committing_…`, see
`testing::committing` in `src/testing.rs`).

Every test application takes `tests/fixtures/app/` as its base path, not the checkout's root: its `public/` holds an
empty Vite manifest, so the tests pass without a built interface, and Git ignores its `storage/`.

DDEV's database tools work as usual: `ddev export-db`, `ddev import-db --file=dump.sql`, `ddev snapshot` and
`ddev snapshot restore`.

## Email

`MAIL_MAILER=mailpit` (the default in `.env.example`) delivers every email, sign-in codes included, to
[Mailpit](https://mailpit.axllent.org), which DDEV runs in the web container. Open its inbox with `ddev mailpit`
(`https://omnia.ddev.site:8026`), or with **Sent emails** in the [dev toolbar](dev-toolbar.md). To read emails in the
logs instead, set `MAIL_MAILER=log`.

To see every email without triggering it, in each language, open the dev toolbar's
[email previews](dev-toolbar.md#email-previews).

The `mailpit` mailer is the application's own (`src/support/mailpit.rs`): it posts to Mailpit's API at
`127.0.0.1:8025`, so it only works inside the DDEV web container. On a server, use `resend` (see
[Set up email delivery](help/en/email.md)).

## Git worktrees

Each worktree is a separate checkout with its own DDEV project, address and database, and they all run at once.
Worktrees live in `.worktrees/` inside the main checkout, which Git ignores. Create and remove them from any
checkout:

```sh
ddev worktree add feature      # .worktrees/feature on branch feature (created if missing), at https://omnia-feature.ddev.site
ddev worktree slim feature     # deletes its build caches and keeps the rest, to free disk space while it waits
ddev worktree remove feature   # deletes its DDEV project, database and build caches, then the worktree
ddev worktree prune            # lists the leftovers of worktrees that are gone, then deletes them once you confirm
```

`ddev worktree add` names the worktree's DDEV project after the main checkout's, a hyphen and the worktree's name
(`omnia-feature`), copies the main checkout's `.env` (so they share the same `APP_KEY`) and starts it. On its first
start, a worktree copies the main checkout's Cargo build cache, so dependencies don't compile again. The worktree's
database starts empty and is migrated automatically. Then work in the worktree's folder: `ddev` commands there act on
its own project.

`ddev worktree slim` is for a worktree that waits, for example for the review of its pull request. Its app keeps
running and its database stays. Before you work there again (a code change, a `git pull`, the tests, a `ddev laravel`
command), run `ddev restart` in it: that copies the main checkout's build cache again, so only the app compiles. If
something compiled before the restart, the restart copies nothing and every dependency compiles: run
`ddev worktree slim`, then `ddev restart`. The command refuses a worktree that is compiling.

`ddev worktree remove` refuses a worktree with uncommitted changes. If Git already removed the worktree, it still
deletes the project, database and build caches; a folder left behind is yours to delete.

### Limit on compile jobs

Cargo runs at most 4 compile jobs at once in each checkout, so that three checkouts can compile together on a machine
with 16 GB of memory without exhausting it. To give one command more, pass `--jobs`: `ddev cargo build --jobs 8`. The
limit doesn't slow the tests down once they are compiled: they still use every processor thread.

It is set in `.ddev/homeadditions/.bashrc.d/omnia.sh`. A checkout that was running before it got the limit, or a new
value, takes it at the next `ddev restart`.

With three checkouts compiling, 4 jobs take about as long as 6 and use less memory. These measurements compile the app
and its tests, with the dependencies already compiled, on 12 processor threads and 16 GB of memory:

| Checkouts compiling | Jobs in each | Peak memory of the builds | Swap used | Time |
| --- | --- | --- | --- | --- |
| 1 | 12 (Cargo's default) | 5.0 to 7.2 GB | 0.1 to 0.3 GB | 45 to 72 s |
| 1 | 6 | 3.5 GB | 0.1 GB | 55 s |
| 1 | 4 | 2.3 to 2.5 GB | under 0.1 GB | 54 to 57 s |
| 3 | 12 (Cargo's default) | 12.1 GB; 14.0 GB in a run stopped for lack of memory | 2.0 to 3.7 GB | 204 s |
| 3 | 6 | 9.3 GB | 0.3 GB | 146 s |
| 3 | 4 | 6.7 to 7.7 GB | 0.2 to 0.4 GB | 144 to 156 s |

### Merge main into a stacked branch

To bring a branch up to date with `main`, run this in its checkout, with nothing uncommitted:

```sh
ddev merge-main
```

It merges `main`, as it is on GitHub, without committing, and lists the files in conflict, if any: resolve them and
`git add` them. Then check the result like any other change, and commit it.

Use it rather than `git merge` when the branch was started from another pull request's. `main` receives a pull request as
a single squashed commit, so Git doesn't recognize the original commits that the branch still has, and reports a
conflict in almost every file that both pull requests changed. `ddev merge-main` compares from the last commit that the
branch took from the merged pull request, which leaves only the real conflicts. On any other branch, it gives the same
result as `git merge --no-ff --no-commit origin/main`.

If `main` reverted the pull request that the branch was started from, the merge removes its changes from the branch too:
the command warns when `main` reverted something.

A branch older than this command doesn't have it: from that branch's checkout, run the main checkout's
`.ddev/commands/host/merge-main` instead.

### Worktrees created by another tool

A tool that creates its own worktrees (an editor or an agent manager) can give them the same setup. Have it run these
on the host, from the worktree's folder:

```sh
<main checkout>/.ddev/worktree-project.sh prepare   # after creating the worktree
<main checkout>/.ddev/worktree-project.sh delete    # before removing it
```

`prepare` names the DDEV project after the main checkout's and the worktree's folder (`omnia-<folder name>`) and copies
`.env`. It doesn't start DDEV, so it is quick: run `ddev start` in the worktree when you need the app, the database or
the tests. It stops with an error if another folder already uses that project name, or if the worktree's
`.ddev/config.yaml` has uncommitted changes (`ddev config` would overwrite them). `delete` deletes the project, its
database and build caches, and leaves alone a project of the same name that belongs to another folder. Both work
wherever the worktree is, as long as its folder's name is lowercase letters, digits and hyphens; put worktrees in
`.worktrees/` so Git ignores them.

Never run `ddev` in a worktree inside the main checkout before `prepare`: until its project is named, DDEV takes the
folder for the main checkout and acts on the main project. A worktree removed without `delete` leaves its project,
database and build caches behind: `ddev worktree prune` finds them.

`git` doesn't work inside a worktree's container (its `.git` file points to the main checkout on the host): run it on
the host.

Google sign-in redirects to the address of the checkout, so each one needs its redirect URI registered in the Google
OAuth client. Sign-in codes work everywhere through Mailpit.

## How it works

| Piece | Where |
| --- | --- |
| `.ddev/config.yaml` | The project: a generic web server, PostgreSQL 18, Node.js 24, the app daemon and its ports |
| `.ddev/web-build/Dockerfile` | Adds Rust (with rustfmt and clippy) and the Laravel CLI to DDEV's web image |
| `.ddev/homeadditions/.bashrc.d/omnia.sh` | Sets `APP_URL`, `CARGO_HOME`, the checkout's build directory and the limit of compile jobs in every shell |
| `.ddev/docker-compose.cache.yaml` | Mounts `~/.cache/omnia` (Cargo's registry and build caches) at the same path |
| `.ddev/commands/` | The `ddev cargo`, `ddev laravel`, `ddev check`, `ddev worktree` and `ddev merge-main` commands |
| `.ddev/worktree-project.sh` | Prepares and deletes a worktree's DDEV project, seeds and deletes its build cache, and prunes leftovers |
| `.ddev/seed-build-cache.sh` | Starts a checkout's build cache from the main checkout's, for a worktree's first start, the next one after `ddev worktree slim`, and pull request evidence |
| `.ddev/evidence-test.sh`, `.ddev/evidence-sign-in.mjs` | Helpers for [pull request evidence](pull-request-evidence.md) |
| `.ddev/measure-speed.mjs` | Measures the pages of a large collection (see [Measuring the speed](items.md#measuring-the-speed)) |
| `.ddev/mockup-frame/` | Frames issue mockups in a browser window or a phone (see [Open an issue](issues.md#add-mockups)) |
| `.ddev/upload-mockups.py` | Uploads the images an issue's body points at to GitHub and prints the body with their addresses (see [Open an issue](issues.md#add-mockups)) |

Helper scripts carry their language's extension (`.sh`, `.py`, `.mjs`). Only the files in `.ddev/commands/` have none,
because DDEV names each command after its file.

The app listens on port 8000 in the web container and DDEV's router serves it on the project's address (ports 80 and
443); Vite is on port 5173 of the same address. The checkout is mounted at `/var/www/html`, and the container runs as
your user, so files it writes (`target/`, `node_modules/`, `public/hot`) belong to you. Cargo's caches live in
`~/.cache/omnia` on the host, mounted at the same path, so the
[framework documentation](#framework-documentation) path opens on the host too.

The project's DDEV configuration sets `APP_URL`, `DATABASE_URL`, `SERVER_HOST`, `SERVER_PORT` and `TRUSTED_PROXIES`
in the container, which take precedence over `.env`.

## Disk space

- `ddev worktree slim` deletes the build caches of a worktree that you keep (see [Git worktrees](#git-worktrees)).
- `ddev worktree remove` deletes a worktree's database and build caches (`~/.cache/omnia/build/omnia-<worktree>` and
  its `.evidence` copy).
- `ddev worktree prune` finds what worktrees removed another way left behind: build caches whose project DDEV no
  longer lists and that no worktree Git still lists, with that project's containers, database and images. It lists
  them and deletes nothing until you confirm. It needs the main checkout's project to be known to DDEV (started
  once): otherwise every cache would look orphaned.
- [Pull request evidence](pull-request-evidence.md) keeps a copy of a checkout's build cache to test base commits:
  delete `~/.cache/omnia/build/<project>.evidence` to free it.
- `ddev cargo clean --workspace` cleans this checkout's own artifacts and keeps the compiled dependencies.
- Deleting `~/.cache/omnia` frees everything; the next start compiles again.
- `ddev stop` keeps the database; `ddev delete` deletes it.

## Framework documentation

The `laravel-rust` crate ships the Markdown documentation for the exact installed version. To find it:

```sh
ddev exec node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs
```

Online: <https://laravel.com/rust/docs/0.x>.
