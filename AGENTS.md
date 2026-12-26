# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, and `installation.rs` for what installs Omnia on a device; add `api.rs` or `channels.rs` when needed).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands (`setup:token`, `google:configure`, `google:disable`, `user:email`, `images:regenerate`, `isbn:update`) and the task schedule (`#[schedule::tasks]` in `mod.rs`).
- `src/http/guards.rs` — The guard that signs in an AI assistant by its access token.
- `src/mcp/` — The MCP server for AI assistants: its tools, what they read, and the text of a review (see `docs/mcp.md`).
- `src/actions/` — Domain operations called by handlers and commands, so both stay lean (e.g. `login_codes`, `setup`, `google_credentials`).
- `src/support/` — Small shared helpers without a better home (e.g. readable `codes`, mail delivery, `toast`, French `typography`, shared with `build.rs`).
- `src/diagnostics.rs` — The diagnostics page of a broken installation, with its texts; its checks are in `src/actions/diagnostics.rs` (see `docs/setup.md#diagnostics`).
- `src/offline.rs` — The page without a connection, with its texts, and the service worker that keeps it on the device (see `docs/deployment.md#installing-omnia`).
- `src/mail.rs` — Mailables and their `PREVIEWS` for the dev toolbar's email previews; their views live in `resources/views/mail/`.
- `src/events/` & `src/listeners/` — Application events and listeners (create when needed).
- `resources/js/lib/i18n.ts` — English and French dictionaries; server messages are translation keys (see `docs/localization.md`).
- `resources/logo/icon.svg` — The source of the logo and of the PNG icons in `public/`; the browser tab's icons come from `public/favicon.svg` (see `docs/design.md#the-logo`).
- `docs/` — Project documentation for developers; update it with every feature.
- `docs/help/` — The help for users, administrators and installers, in `en/` and `fr/`; `build.rs` compiles it into the binary, `src/help.rs` holds the result, and `/help` serves it to signed-in users by permission and its public pages to signed-out visitors (see `docs/help-pages.md`).
- `database/migrations/` — Database migrations.
- `database/seeders/` — The default seeder and `demo_data`, the demo data (see `docs/dev-toolbar.md#demo-data`), with its images in `images/`: every one is under a free license, noted in the `LICENSES.md` beside them.
- `resources/js/pages/` — Inertia React page components; one with the application's header sets `Page.layout = appLayout` (`helpLayout` for the help, which visitors also read) and never wraps itself in `AppLayout` (see `docs/design.md#the-header`).
- `tests/` — Feature and direct component tests (`#[laravel::test]`).
- `.claude/agents/` — Project subagents (`pre-commit-reviewer`, `docs-reviewer`).
- `.claude/settings.json` — Project Claude Code settings (a hook on `git commit` that reminds to run `ddev check` and both reviewers, and the evidence-kit plugin with its marketplace).
- `.ddev/` — The DDEV development environment (one project per checkout, with its own PostgreSQL), and its `cargo`, `laravel`, `check`, `worktree` and `merge-main` commands, plus `worktree-project.sh`, `seed-build-cache.sh`, the pull request evidence helpers (`evidence-test.sh`, `evidence-sign-in.mjs`), `measure-speed.mjs`, which times the pages of a large collection (see `docs/items.md#measuring-the-speed`), `mockup-frame`, which frames issue mockups, and `upload-mockups.py`, which uploads them to GitHub.

## Commands

Everything runs in DDEV (see `docs/installation.md`); the host only needs Docker, DDEV and Git. Never run `cargo`, `npm`, `node` or `laravel` on the host: run them with `ddev cargo`, `ddev npm`, `ddev exec node` and `ddev laravel`, in the current checkout's web container. The only exceptions are pull request evidence and issue mockups: evidence-kit, `.ddev/evidence-sign-in.mjs` and the Playwright screenshots of mockups run on the host with Node.js, and `.ddev/mockup-frame/frame.py` and `.ddev/upload-mockups.py` with Python (see `docs/pull-request-evidence.md` and `docs/issues.md`).

- Start this checkout (main or worktree): `ddev start`, then `ddev describe` for its addresses and `ddev logs -f` for its output
- Git worktrees live in `.worktrees/`: create one with `ddev worktree add <name>` and remove it with `ddev worktree remove <name>` (drops its project, database and build caches), from any checkout; never use `git worktree add` or `remove` alone, because DDEV takes an unprepared worktree for the main project (a tool that makes its own worktrees runs `.ddev/worktree-project.sh prepare` and `delete` around them; evidence-kit's throwaway worktrees in `.evidence/worktrees/` are the exception)
- In a worktree that another tool created and prepared (see `docs/installation.md#worktrees-created-by-another-tool`), DDEV isn't started: run `ddev start` there when the task needs the app, the database or the tests
- Free the build caches of a worktree that waits (e.g. its pull request is in review): `ddev worktree slim <name>`; its app keeps running. Run `ddev restart` in it before working there again (code, `git pull`, tests, commands)
- Clean up the leftovers of worktrees that are gone: `ddev worktree prune` (it asks before deleting)
- Bring a branch up to date with `main`: `ddev merge-main` in its checkout, never `git merge main` (it leaves out the false conflicts of a branch started from another pull request's, and doesn't commit; see `docs/installation.md#merge-main-into-a-stacked-branch`)
- Run every check that a commit must pass: `ddev check` (format, lint and tests of Rust and of the frontend; it changes no file and prints the output of failed checks only)
- Run tests: `ddev cargo test` (filter by name, e.g. `ddev cargo test posts`)
- Run frontend unit tests (Vitest): `ddev npm test`
- Run app commands: `ddev laravel <command>` (e.g. `ddev laravel route:list`, `ddev laravel migrate`)
- Lint Rust: `ddev cargo clippy --all-targets`
- Format Rust: `ddev cargo fmt`
- Typecheck frontend: `ddev npm run types:check`
- Lint/format frontend: `ddev npm run check` / `ddev npm run check:fix`
- Build frontend assets: `ddev npm run build` (or `ddev npm run build:ssr` for SSR)
- Framework docs path: `ddev exec node .agents/skills/writing-laravel-rust-apps/scripts/docs-path.mjs` (the printed path is readable on the host)

## Conventions

- Everything written to this repository is in English, even when the user speaks another language. The exception is the French help, `docs/help/fr/`, written in Quebec French.
- Never create CLAUDE.md, .claude/CLAUDE.md or CLAUDE.local.md: it would make Claude Code ignore this file.
- This file is maintained for this project: when upgrading `laravel-rust` or the starter kit, merge relevant changes into it by hand; never replace it with the template's copy.
- Commit messages follow [Conventional Commits](https://www.conventionalcommits.org): `<type>(<optional scope>): <imperative summary>`, with types `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`; mark breaking changes with `!` or a `BREAKING CHANGE:` footer.
- Never add Co-Authored-By or any other AI attribution line to commits, merge requests or any other content.
- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers and console commands lean: they validate or ask, call, and respond or print. Put multi-step domain operations, transactions and external API calls in `src/actions/`, guards shared by several routes in middleware, and never write the same logic twice. Keep handlers resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Before every commit, in this order:
  1. Run `ddev check` and fix what fails, until it passes: the reviewers run no check.
  2. Run the `pre-commit-reviewer` agent (with the planned commit message) and the `docs-reviewer` agent in parallel on the pending changes. They only report. In Claude Code, the main conversation starts them in the background, which gives the IDs to continue them; a subagent starts them in the foreground, because it may never receive the report of a background agent.
  3. Fix what they report, then send the fixes to the same two agents (`SendMessage` in Claude Code), until both pass: they check their findings and what changed since, not the whole change again. When an agent can't be continued (a subagent's reviewers never can), start a new one with its findings and the list of what changed since. When the fixes rewrite much of the change, start again at step 1 with new agents.
  4. If anything changed since `ddev check` last passed, run it again, and send the two agents any fix that it needs. Commit once all three pass on the same changes.
- Before opening a pull request that touches authentication, permissions, deletions, concurrent writes or migrations, look for bugs too, which the two reviewers don't do: run `/code-review high` (Claude Code's own review; another agent uses its equivalent) once on the branch, and fix the confirmed findings.
- Every email the application sends has a preview in `PREVIEWS` (`src/mail.rs`), so the dev toolbar shows it (see `docs/dev-toolbar.md#email-previews`).
- Follow the interface rules in `docs/design.md` for every page and dialog; when a new rule is decided, add it there. Build forms with `useForm` from `@/hooks/use-form` and `Form` from `@/components/form`, never Inertia's own, so a field's error clears as soon as it changes.
- Record every change to users, settings, item types, entity types, items and entities, and every security event, in the activity log, but for setup, demo data, the dev toolbar's shortcuts, refused sign-ins, the order and the display (list or grid) each user chooses for a list and the views they save (see `docs/activity-log.md#what-is-recorded`): models through `ActivityModel`, anything else through `actions::activity_log::Entry`, and console commands and scheduled tasks run their writes in `activity_log::as_author(Author::Console, …)` (see `docs/activity-log.md#recording-something-new`).
- Keep the help in step with the interface: a change users can see (a page, button, label, setting, permission, flow or limit) updates the help page that covers it in both languages, or adds one when none does (see `docs/help-pages.md`).
- Review every documentation change (`docs/`, README, this file) with the `documentation` and `documentation-writer` skills: write for the reader, put the most useful information first, link rather than duplicate, and keep each page to one Diátaxis type.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself. A test that saves, deletes or seeds images fakes the disk, or it changes files that the other tests share (see `docs/images.md#tests`). A test of what two connections do at once uses `testing::committing`, whose writes are committed to a database of its own.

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
- `documentation` — Writing READMEs, runbooks, architecture and onboarding docs; installed from `anthropics/knowledge-work-plugins`.
- `documentation-writer` — Structuring docs by the Diátaxis framework (tutorial, how-to, reference, explanation); installed from `github/awesome-copilot`.

`.claude/skills` is a single symlink to `.agents/skills`, so Claude Code sees every skill. Install new skills with the `universal` agent only, e.g. `npx skills add <source> -p -a universal`, so the installer writes to `.agents/skills` and does not create per-skill links through that symlink. Never edit vendored skills by hand: update them with `npx skills update`.

## Issues

Ideas and bugs become GitHub issues written from the code, in English, and opened directly with `gh`. An issue that touches the interface always includes PNG mockups of every screen it changes, in the proposed state and Omnia's real style, on a desktop and on a phone. Follow `docs/issues.md`.

<!-- evidence-kit:rule:start -->
## Pull request evidence

Every pull request in this repository carries evidence that the change works.
Before you open or update a PR, follow the evidence-kit `prove-pr` skill (`evidence-kit:prove-pr` in
Claude Code; other agents read https://github.com/redhaven-oss/evidence-kit/blob/main/skills/prove-pr/SKILL.md):

1. Commit your work, then run `evidence-kit classify` to see what kind of evidence the diff calls for.
2. Record it: a headless demo video or screenshots for UI changes, an A/B benchmark for performance work,
   a fail-on-base / pass-here test for bug fixes, transcripts for CLI, API and migration changes.
3. Check every artifact yourself before marking it PROVEN. Never mark a claim PROVEN that the artifact
   does not visibly show. Write claims and reasons for a reviewer who has not read the code: one fact
   per sentence, short sentences, plain words, no commands or exit codes (see the skill's
   `references/writing.md`).
4. Open the PR, then run `evidence-kit post`. After every later push, refresh the evidence and post again.

If a change needs no evidence (docs, comments, formatting), run `evidence-kit none --reason "<why>"`.
Use only fixture accounts and fake data in recordings; never real customer data or real secrets.
<!-- evidence-kit:rule:end -->

Recordings and screenshots hide the dev toolbar's button unless they start at `?dev_toolbar=show` (see `docs/pull-request-evidence.md#record-a-ui-change`).
