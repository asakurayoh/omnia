# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`, `files.rs` for the files at the root of `public/`, and `dev.rs` for the `local` environment only).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/actions/` — Operations that handlers, jobs and commands share.
- `src/jobs/` — Queued jobs.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `src/mail/` — Emails and their previews. The views are in `resources/views/mail/`.
- `src/support/` — Shared types and custom drivers, like the Mailpit transport, and the addresses of the pages in both languages.
- `src/rules.rs` — Validation rules that several forms share, like the one for an email address.
- `lang/` — Translations, for the server and the pages. The key is the English text.
- `database/migrations/` — Database migrations.
- `resources/js/pages/` — Inertia React page components.
- `resources/js/layouts/` & `resources/js/components/` — Page layouts and shared components. `components/ui/` holds the base components.
- `resources/js/dev/` — The developer toolbar, for the `local` environment only.
- `resources/js/hooks/` & `resources/js/lib/` — Shared React hooks and helpers.
- `docs/` — Documentation for developers, one page per topic.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).
- `.claude/` — Claude Code's project settings and agents. `.claude/skills` is a link to `.agents/skills`.

## Commands

The application runs in DDEV: run Rust, Node.js and database commands through `ddev`, and Git on the host. See `docs/development.md` for the environment and worktrees.

- Run every check that CI runs: `ddev check` (or `ddev check rust` / `ddev check frontend`)
- Run tests: `ddev cargo test` (filter by name, e.g. `ddev cargo test posts`) and `ddev npm test`
- Run app commands: `ddev laravel <command>` (e.g. `ddev laravel route:list`, `ddev laravel list`, `ddev laravel migrate --database postgres`)
- Lint Rust: `ddev cargo clippy --all-targets`
- Format Rust: `ddev cargo fmt`
- Typecheck frontend: `ddev npm run types:check`
- Lint/format frontend: `ddev npm run check` / `ddev npm run check:fix`
- Build frontend assets: `ddev npm run build` (or `ddev npm run build:ssr` for SSR)

## Workflow

The [Superpowers](https://github.com/obra/superpowers) plugin guides the work from the idea to the pull request. These rules take precedence over its skills:

- **Worktrees:** Orca creates and deletes them (see `docs/development.md`). Never create one yourself, remove one only after its merge (see **Finishing**), and never commit on `main`: it only accepts pull requests.
- **Specs and plans:** save them in `.superpowers/specs/` and `.superpowers/plans/`, which Git ignores, instead of `docs/superpowers/`. Never commit them.
- **Checks:** `ddev check` is the full test suite. It must pass before the reviews, and again after the last fix.
- **Reviews:** once per branch, before opening the pull request, run two reviewers in parallel. Superpowers' code reviewer (`requesting-code-review`) reviews the code: ask it to read this file and to check the conventions below, duplicated code included. The `docs-reviewer` agent reviews the documentation. Skip the code reviewer when the branch changes no code. Fix what they find, and have the same reviewers check the fixes.
- **Approvals:** the user approves the design, then the plan. When an issue is small and precise, present both in one message and ask once.
- **Finishing:** open a pull request; never merge locally. Merge it only when the user approves that pull request, with a squash merge. Then delete the remote branch, then the local one with `git fetch`, `git switch --detach origin/main` and `git branch -D <branch>` (a plain `git switch --detach` stays on the branch's commits, which a squash merge never puts on `main`, so Orca saves them in a new `detached-…` branch), tell the user that the work is done, and, as the very last step, remove the worktree with `orca worktree rm --worktree path:<path> --run-hooks`: this also deletes its DDEV project and database, and ends your session. If the worktree has uncommitted changes, stop and ask instead.

## Issues and pull requests

A feature or a bug starts from a GitHub issue. A small fix that the user asks for directly doesn't need one.

- **Before starting:** read the issue with its comments, and check that no open issue blocks it. If one does, tell the user and stop: the issue waits until the other's pull request is merged.
- **When starting:** move the issue to `En cours` in its GitHub Project, with `gh project item-edit`. If it isn't in the Project yet, add it first with `gh project item-add`. The Project's automations handle the later statuses.
- **Branches:** always start from an up-to-date `main`, never from another pull request's branch.
- **Open pull requests:** two at most, not counting Dependabot's. At the limit, tell the user instead of opening a third.
- **Pull request:** write `Closes #<number>` in its description, so that GitHub links the issue and closes it on merge.
- **Decisions:** specs and plans disappear with the worktree. Record in the issue or the pull request any decision worth keeping, and in the documentation what readers need to know.

## Conventions

- Write everything in this repository in English, even when the user speaks another language: code, documentation, commits, issues and pull requests.
- Follow [Conventional Commits](https://www.conventionalcommits.org) for commit messages and pull request titles: `<type>(<optional scope>): <imperative summary>`.
- Never add `Co-Authored-By` or any other AI attribution to commits, pull requests or any other content.
- Update the documentation in the same pull request as the change it describes. Write it with the `documentation` and `documentation-writer` skills. `README.md` stays a short home page: each topic has its own page in `docs/`, linked from the README. Create a page only when its topic exists.
- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers and console commands lean: they validate, call, and respond. Put multi-step domain operations and transactions in plain async functions under `src/actions/`, and never write the same logic twice.
- Build pages as `docs/design.md` says: base components, colors by role, and every text in English and in French, through the translation functions.
- Give every email a preview: add it to `previews()` in `src/mail/mod.rs`, built through the email's real constructor. Its text must exist in English and in French.
- Create an account or change its email through the model, in a transaction on the `postgres` connection: its hooks lock the address and refuse one that is reserved after a change. An update by query skips them.
- Give a new feature its shortcuts in the developer toolbar and its demo data, when they save steps: see `docs/developer-toolbar.md`.
- Never rely on the order of ULIDs: two of the same millisecond sort at random. Sort by `created_at`, or by a column that PostgreSQL numbers when the exact order matters, like `position` in the journal.
- Keep handlers resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Keep the data of each space apart. See **Spaces** below before you add a table, a page of a space, a job, a file or a cache key.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. A test that opens a page calls `app::testing::install(..)` first, which finishes the setup and returns the superadmin: until then, every page redirects to `/setup`. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Spaces

A space (`Space`) is what the `tenancy` crate calls a tenant. PostgreSQL's row-level security protects its rows, even when a query forgets to filter. Read the crate's [guides](https://github.com/asakurayoh/tenancy-laravel-rust/tree/288f9dd4bdf6cdf0f108146596e514455934699c/docs/guide), at the commit that `Cargo.toml` pins, before you use its API.

- **A table that belongs to spaces:** create it without unique index or foreign key to another such table, call `tenancy::rows::belongs_to_tenant(tx, "<table>")` in the same migration, then add those with `tenancy::rows::unique` and `tenancy::rows::foreign`. The `tenant_id` column fills itself: leave it out of the model.
- **A table that the whole installation shares:** add it to `SHARED_TABLES` in `tests/database_tables.rs`, and give its model `#[model(connection = "postgres")]`. PostgreSQL doesn't protect it. A test fails when a table is neither protected nor shared.
- **A space being deleted:** nobody may open it, change it or get an email from it. Read a space with `Space::not_deleted()`. Use `Space::query()` only to list the spaces in the administration or the developer toolbar, or to delete, restore or erase one. A `space: Space` parameter of a route can also be one being deleted, so check again in the action.
- **What an erased space leaves:** nothing may remain of a space once it is erased. Add a row of each new table of spaces to `fill` in `tests/space_erasure.rs`, which fails without it. Give a shared table that refers to `spaces` a foreign key with `cascade_on_delete()`, and a row in `fill` too. A place that is neither a table, a file nor the cache needs its own step in `actions::space_deletion::erase`. Call `spaces::name_in_jobs` before you queue an email or a job about a space from outside it, or the erasure can't find it.
- **A page of a space:** add its route to the `/{tenant}` group of `src/routes/web.rs`, which opens the space to its members and to the superadmins who visit it, and take `Current<Space>` when you need the space itself. Nowhere else may open the space of a request.
- **Who belongs to a space:** read and write memberships only through `src/actions/memberships.rs`, invitations through its `invitations` module, and the requests about managers through its `manager_requests` module. Their tables are shared, so PostgreSQL doesn't protect them. Lock the space with `locked` before a change.
- **Item types, their fields and the places of those:** write them only through `src/actions/item_types.rs` and its `fields` and `shared_fields` modules, inside `locked`, which makes these changes wait for each other in a space. PostgreSQL doesn't see an address that a shared field takes: call `fields::taken` before you give a type a field or change an address. See `docs/item-types.md`.
- **A page for managers:** add its route to `management` in `src/routes/web.rs`, which answers 403 to the other members. Hiding its link isn't enough.
- **A superadmin who visits a space:** they have the rights of a manager, whatever their membership, so don't rely on `memberships::role`. In a page of a space, read the `Role` of the request instead, and ask `visits::is_under_way()` where a visitor differs from a manager. Put a page that only makes sense for a member behind `only_members`. Read and write visits only through `src/actions/visits.rs`.
- **A change to record in the journal of a space:** commit it, then call `actions::journal::record`, which marks it by itself during a visit. Give its action a title in `src/support/journal.rs`, and its details a label if they are new: a test fails without the title.
- **A page outside spaces:** add the first segment of its path, in both languages, to `RESERVED_ADDRESSES` in `src/config/tenancy.rs`, so that no space takes it as its address.
- **A public file:** put it in a folder of `public/` whose name is in `TECHNICAL_PATHS`, next to `RESERVED_ADDRESSES`, like `images`. The `/{tenant}` group takes any path of one segment first, so a file at the root of `public/` is only served through a route of its own in `src/routes/files.rs`, like `robots.txt`. Its name must have a dot, which the address of a space can't have.
- **A job:** return `of_space()`, from `src/jobs/of_space.rs`, from the `middleware` of a job of a space: it opens the space, and drops the job when the space is being deleted. Return `TenantAware` from any other job. Without one of them, its queries on the default connection, which every table of spaces uses, fail. Give it the ID of a row of a space, not the model: Laravel would reload the model before the space is open. For a job of a space, build the `unique_id` or `debounce_id` with `spaces::cache_key`, or the job of one space silently drops or cancels another's.
- **Other queued work:** middleware doesn't cover the steps of a workflow, the `failed` hook of a job or a workflow, the callbacks of a chain or a batch, or a notification channel of our own. Wrap their queries in `tenancy::queue::as_tenant`.
- **A command or a scheduled task:** wrap its queries in `space.run(async { .. })` or `tenancy::central(async { .. })`.
- **A file or a cache key of a space:** name it with `spaces::file_path` or `spaces::cache_key`. PostgreSQL doesn't protect them.
- **A test that a space can't see another's rows:** use `create_committing`, as `tests/space_isolation.rs` does, with a database name that no other test uses. `refresh_database` gives each space its own transaction, so the test would pass even without protection.
- **A test where a space reads shared rows that the test creates**, such as users: use `create_committing` too. Under `refresh_database`, the space doesn't see them, and a foreign key to them fails.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, two-factor authentication, personal access tokens, password confirmation, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `ai-sdk` — AI agents, tools, structured output, streaming chat, conversations, embeddings, media generation, classification, and AI fakes.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
- `documentation` — Writing READMEs, runbooks, and architecture and onboarding documentation.
- `documentation-writer` — Structuring documentation with Diátaxis: tutorial, how-to guide, reference or explanation.

The last two come from other repositories, recorded in `skills-lock.json`. Never edit them by hand. Install a skill with `ddev npx skills add <source> --skill <name> -p -a universal`, and update them with `ddev npx skills update -p`.
