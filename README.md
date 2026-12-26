# Omnia

Manage your collection of everything.

*Omnia* is Latin for "all things". The app is meant to catalogue any kind of collection — not just books or games,
but everything you collect — hence the name.

> [!NOTE]
> Omnia is at an early stage. What works today: first-run setup, sign-in with Google or a one-time code, an admin
> settings page, item types and entity types with their properties, a collection to add, copy, edit and delete items in,
> one or several at once, with a page per item type, shared entities, like authors, that items link to, filters and a
> sort order on the lists, and AI assistants that read and fill a collection. Searching comes next.

## Quick start

You need Git, Docker and [DDEV](https://ddev.com); everything else runs in containers, except the tools that record
[pull request evidence](docs/pull-request-evidence.md) and [issue mockups](docs/issues.md#add-mockups).

```sh
git clone <repository-url> omnia
cd omnia
ddev start                # first start compiles everything: a few minutes
ddev laravel setup:token  # the token the setup page asks for
```

Open <https://omnia.ddev.site>, enter the token and create the administrator. Sign-in codes arrive in Mailpit
(`ddev mailpit`).
See [Development environment](docs/installation.md) for the details.

## Help

For the people who install, administer and use Omnia. The same pages show in the application, under **Help** in the
account menu, for each user's permissions, and to signed-out visitors for the public ones (see
[help pages](docs/help-pages.md#routes)). Also in [French](docs/help/fr/).

- [Install Omnia on a server](docs/help/en/install.md), then [Getting started](docs/help/en/getting-started.md): from
  a fresh install to the first item type
- [Set up email delivery](docs/help/en/email.md) and [Back up and restore](docs/help/en/backup.md)
- [Get back into Omnia](docs/help/en/recover-access.md), [Troubleshooting](docs/help/en/troubleshooting.md) and the
  [Server reference](docs/help/en/server-reference.md): commands, processes, environment variables
- [Item types, properties and items](docs/help/en/concepts.md), [Manage your collection](docs/help/en/my-collection.md),
  [Read the statistics of your collection](docs/help/en/statistics.md), [Add and edit
  entities](docs/help/en/entities.md),
  [Sign in](docs/help/en/sign-in.md), [How sign-in works](docs/help/en/how-sign-in-works.md),
  [Change your profile or theme](docs/help/en/profile.md), [Install Omnia on your
  device](docs/help/en/install-on-device.md), [Connect an AI assistant](docs/help/en/assistants.md)
- [Manage item types](docs/help/en/item-types.md), [Manage entity types](docs/help/en/entity-types.md), [Property
  types](docs/help/en/property-kinds.md), [Settings](docs/help/en/settings.md), [Turn on Google
  sign-in](docs/help/en/google.md), [Activity log](docs/help/en/activity-log.md)

## Documentation

For developers:

- [Development environment](docs/installation.md): DDEV, commands, Git worktrees
- [Dev toolbar](docs/dev-toolbar.md): local shortcuts to reset, fill with demo data, sign in, fake Google, preview and read emails, read the logs, switch language and theme, hide the button
- [Deployment](docs/deployment.md): what a production build holds and changes
- [First-run setup](docs/setup.md): the setup token, the first administrator, and the diagnostics page of a broken installation
- [Help pages](docs/help-pages.md): writing the help, and how the application builds and serves it
- [Pull request evidence](docs/pull-request-evidence.md): demo videos and fail-then-pass tests posted on pull requests, with evidence-kit
- [Open an issue](docs/issues.md): how ideas and bugs become issues, with mockups of every screen they change

How the application works:

- [Authentication](docs/authentication.md): Google and one-time codes, who may see what
- [Permissions](docs/permissions.md): roles, permissions and how to check them
- [Profile](docs/profile.md): editing one's name, and changing one's email through a confirmation link, with a link to undo it
- [Settings](docs/settings.md): application settings and the admin page
- [Item types](docs/item-types.md): the kinds of items, their properties and the admin page
- [Entity types](docs/entity-types.md): the people, companies or places items refer to, and what they share with item types
- [Entities](docs/entities.md): the authors, publishers and others that every user shares, their titles and duplicates
- [Items](docs/items.md): the items of each user's collection, their values and the **My collection** page
- [Statistics](docs/statistics.md): the numbers of each user's collection, their charts and the **Statistics** page
- [Images](docs/images.md): how uploaded images are checked, reduced, stored, shown, made again and deleted
- [Activity log](docs/activity-log.md): who signed in and changed what, the admin page to read it, and the history of an
  item or an entity
- [AI assistants](docs/mcp.md): the MCP server, how an assistant connects, reads and writes
- [Localization](docs/localization.md): English and French
- [Interface design rules](docs/design.md): fields, images, dialogs, lists, tables and feedback

## Contributing

- Read [AGENTS.md](AGENTS.md): project layout, commands and code conventions (for people and coding agents alike).
- Run everything through `ddev`, never `cargo` or `npm` on the host.
- Before committing: `ddev check`, which runs the format, lint and test checks of Rust and of the frontend.
- Commit messages follow [Conventional Commits](https://www.conventionalcommits.org).
- Update the documentation in `docs/` with every feature.

---

Built with [Laravel for Rust](https://laravel.com/rust/docs/0.x), Inertia, React and the
[shadcn Laravel starter kit](https://github.com/shadcn/laravel-starter-kits).
