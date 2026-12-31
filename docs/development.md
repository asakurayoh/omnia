# Development environment

How to run Omnia on your computer, work on several branches at once and set up AI agents. To install it the first time,
follow the [quick start](../README.md#quick-start).

Rust, Node.js and PostgreSQL run in [DDEV](https://ddev.com) containers: run their commands through `ddev`. The server
restarts when the Rust code changes, and the browser updates when the frontend does.

## Commands

| Command | What it does |
| --- | --- |
| `ddev check` | Runs every check that CI runs. `ddev check rust` and `ddev check frontend` run one side |
| `ddev laravel <command>` | Runs a console command, like `ddev laravel route:list` |
| `ddev cargo <arguments>` | Runs Cargo, like `ddev cargo test welcome` |
| `ddev npm <arguments>` | Runs npm, like `ddev npm run check:fix` |
| `ddev psql` | Opens the database |
| `ddev mailpit` | Opens the emails that the application sent |
| `ddev logs -f` | Follows the output of the server, the queue worker and Vite |

Some database commands need one more option: see [Spaces](spaces.md#database-commands).

## Worktrees

Each Git worktree gets its own DDEV project, address and database, so that several branches can run side by side.

[Orca](https://orca.dev) does it by itself, from `orca.yaml`: it prepares a new worktree before the agent starts, and
cleans up when you delete it. From Orca's command line, deleting needs `orca worktree rm --run-hooks`.

Without Orca, run the same script from the worktree:

```sh
git worktree add ../omnia-worktrees/my-feature -b my-feature
cd ../omnia-worktrees/my-feature
bin/worktree setup    # https://omnia-my-feature.ddev.site

# Once you are done
bin/worktree archive
cd -
git worktree remove ../omnia-worktrees/my-feature
```

Run Git on the host: in a worktree, it doesn't work inside the container. To free memory, stop the projects you don't
use with `ddev stop`.

## AI agents

[AGENTS.md](../AGENTS.md) holds the conventions and the workflow that AI agents follow. The workflow relies on the
[Superpowers](https://github.com/obra/superpowers) plugin. In Claude Code, install it once, from the main checkout:
installed from a worktree, it stops working in every checkout once that worktree is deleted.

```sh
claude plugin install superpowers@claude-plugins-official --scope project
```

Agents also use [GitHub CLI](https://cli.github.com) on the host, to read issues, move them in the GitHub Project and
open pull requests. Log in with `gh auth login`, then give it access to projects with `gh auth refresh -s project`.
