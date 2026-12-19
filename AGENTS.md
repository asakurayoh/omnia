# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`; add `api.rs` or `channels.rs` when needed).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands (`setup:token`, `google:configure`).
- `src/actions/` — Reusable domain operations called by handlers (e.g. `login_codes`).
- `src/support/` — Small shared helpers without a better home (e.g. readable `codes`, mail delivery).
- `src/mail.rs` — Mailables; their views live in `resources/views/mail/`.
- `src/events/` & `src/listeners/` — Application events and listeners (create when needed).
- `resources/js/lib/i18n.ts` — English and French dictionaries; server messages are translation keys (see `docs/localization.md`).
- `docs/` — Project documentation; update it with every feature.
- `database/migrations/` — Database migrations.
- `resources/js/pages/` — Inertia React page components.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Development setup (prerequisites, PostgreSQL in Docker, worktrees): see `docs/installation.md`. Start the database with `docker compose up -d --wait`.
- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Everything written to this repository is in English, even when the user speaks another language.
- Never create CLAUDE.md, .claude/CLAUDE.md or CLAUDE.local.md: it would make Claude Code ignore this file.
- This file is maintained for this project: when upgrading `laravel-rust` or the starter kit, merge relevant changes into it by hand; never replace it with the template's copy.
- Commit messages follow [Conventional Commits](https://www.conventionalcommits.org): `<type>(<optional scope>): <imperative summary>`, with types `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`; mark breaking changes with `!` or a `BREAKING CHANGE:` footer.
- Never add Co-Authored-By or any other AI attribution line to commits, merge requests or any other content.
- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.
- `shadcn` — Adding, searching, styling and composing shadcn/ui (UI SDK) components; installed from `shadcn-ui/ui` and pinned in `skills-lock.json`.

`.claude/skills` is a single symlink to `.agents/skills`, so Claude Code sees every skill. Install new skills with the `universal` agent only, e.g. `npx skills add <source> -p -a universal`, so the installer writes to `.agents/skills` and does not create per-skill links through that symlink. Never edit vendored skills by hand: update them with `npx skills update`.
