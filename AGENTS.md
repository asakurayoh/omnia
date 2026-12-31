# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`, and `dev.rs` for the `local` environment only).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `src/mail/` — Emails and their previews. The views are in `resources/views/mail/`.
- `src/support/` — Shared types and custom drivers, like the Mailpit transport.
- `lang/` — Translations. The key is the English text.
- `database/migrations/` — Database migrations.
- `resources/js/pages/` — Inertia React page components.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).
- `.claude/` — Claude Code's project settings and agents. `.claude/skills` is a link to `.agents/skills`.

## Commands

The application runs in DDEV: run Rust, Node.js and database commands through `ddev`, and Git on the host. See `README.md` for the environment and worktrees.

- Run every check that CI runs: `ddev check` (or `ddev check rust` / `ddev check frontend`)
- Run tests: `ddev cargo test` (filter by name, e.g. `ddev cargo test posts`) and `ddev npm test`
- Run app commands: `ddev laravel <command>` (e.g. `ddev laravel route:list`, `ddev laravel list`, `ddev laravel migrate`)
- Lint Rust: `ddev cargo clippy --all-targets`
- Format Rust: `ddev cargo fmt`
- Typecheck frontend: `ddev npm run types:check`
- Lint/format frontend: `ddev npm run check` / `ddev npm run check:fix`
- Build frontend assets: `ddev npm run build` (or `ddev npm run build:ssr` for SSR)

## Workflow

The [Superpowers](https://github.com/obra/superpowers) plugin guides the work from the idea to the pull request. These rules take precedence over its skills:

- **Worktrees:** Orca creates and deletes them (see `README.md`). Never create one yourself, remove one only after its merge (see **Finishing**), and never commit on `main`: it only accepts pull requests.
- **Specs and plans:** save them in `.superpowers/specs/` and `.superpowers/plans/`, which Git ignores, instead of `docs/superpowers/`. Never commit them.
- **Checks:** `ddev check` is the full test suite. It must pass before the reviews, and again after the last fix.
- **Reviews:** once per branch, before opening the pull request, run two reviewers in parallel. Superpowers' code reviewer (`requesting-code-review`) reviews the code: ask it to read this file and to check the conventions below, duplicated code included. The `docs-reviewer` agent reviews the documentation. Skip the code reviewer when the branch changes no code. Fix what they find, and have the same reviewers check the fixes.
- **Approvals:** the user approves the design, then the plan. When an issue is small and precise, present both in one message and ask once.
- **Finishing:** open a pull request; never merge locally. Merge it only when the user approves that pull request, with a squash merge. Then delete the remote branch, tell the user that the work is done, and, as the very last step, remove the worktree with `orca worktree rm --worktree path:<path> --run-hooks`: this also deletes its DDEV project and database, and ends your session. If the worktree has uncommitted changes, stop and ask instead.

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
- Update the documentation in the same pull request as the change it describes. Write it with the `documentation` and `documentation-writer` skills.
- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers and console commands lean: they validate, call, and respond. Put multi-step domain operations and transactions in plain async functions under `src/actions/` (create it when needed), and never write the same logic twice.
- Give every email a preview: add it to `previews()` in `src/mail/mod.rs`, built through the email's real constructor. Its text must exist in English and in French.
- Keep handlers resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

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
