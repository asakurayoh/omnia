# Omnia

Manage your collection of everything.

*Omnia* is Latin for "all things". The app is meant to catalogue any kind of collection — not just books or games,
but everything you collect — hence the name.

> [!NOTE]
> Omnia is at an early stage. What works today is the groundwork: first-run setup, sign-in with Google or a one-time
> code, and an admin settings page. Collections come next.

## Quick start

You need Git, Docker and [DDEV](https://ddev.com); everything else runs in containers.

```sh
git clone <repository-url> omnia
cd omnia
ddev start                # first start compiles everything: a few minutes
ddev laravel setup:token  # the token the setup page asks for
```

Open <https://omnia.ddev.site>, enter the token and create the administrator. Sign-in codes arrive in Mailpit
(`ddev mailpit`).
See [Development environment](docs/installation.md) for the details.

## Documentation

For developers and operators:

- [Development environment](docs/installation.md): DDEV, commands, Git worktrees
- [Dev toolbar](docs/dev-toolbar.md): local shortcuts to reset, fill with demo data, sign in, fake Google, preview emails, switch language and theme
- [Deployment](docs/deployment.md): building, environment and processes on a server
- [First-run setup](docs/setup.md): the setup token and the first administrator

How the application works:

- [Authentication](docs/authentication.md): Google and one-time codes, who may see what
- [Permissions](docs/permissions.md): roles, permissions and how to check them
- [Profile](docs/profile.md): editing one's name, and changing one's email through a confirmation link, with a link to undo it
- [Settings](docs/settings.md): application settings and the admin page
- [Item types](docs/item-types.md): the kinds of items, their properties and the admin page
- [Activity log](docs/activity-log.md): who signed in and changed what, and the admin page to read it
- [Localization](docs/localization.md): English and French
- [Interface design rules](docs/design.md): fields, dialogs, lists, tables and feedback

## Contributing

- Read [AGENTS.md](AGENTS.md): project layout, commands and code conventions (for people and coding agents alike).
- Run everything through `ddev`, never `cargo` or `npm` on the host.
- Before committing: `ddev cargo test`, `ddev cargo clippy --all-targets`, `ddev cargo fmt`,
  `ddev npm run types:check` and `ddev npm run check`.
- Commit messages follow [Conventional Commits](https://www.conventionalcommits.org).
- Update the documentation in `docs/` with every feature.

---

Built with [Laravel for Rust](https://laravel.com/rust/docs/0.x), Inertia, React and the
[shadcn Laravel starter kit](https://github.com/shadcn/laravel-starter-kits).
