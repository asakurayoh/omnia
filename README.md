# Omnia

Manage your collection of everything.

*Omnia* is Latin for "all things": the application is meant to catalogue any kind of collection. It is at its very
beginning: people can sign in and manage their profile, superadmins can create and visit spaces, and managers can invite
people to them, describe their item types with their fields, change their settings and read their journal. Spaces
don't hold items yet.

Collections are personal: Omnia always asks search engines not to index it, with the `X-Robots-Tag` header.
`robots.txt` lets robots visit, because they must fetch a page to read its header.

It is built with [Laravel for Rust](https://laravel.com/rust), [Inertia](https://inertiajs.com), React, TypeScript,
Tailwind CSS and PostgreSQL.

## Quick start

You need Git, Docker and [DDEV](https://ddev.com). Everything else runs in containers.

```sh
git clone https://github.com/asakurayoh/omnia.git
cd omnia
ddev start
```

The first start compiles everything, which takes a few minutes; `ddev logs -f` shows the progress. Then show the setup
token, and open <https://omnia.ddev.site> to create the first account with it:

```sh
ddev laravel setup:token
```

You then sign in with a code sent by email, which `ddev mailpit` shows.

## Documentation

- [Development environment](docs/development.md): commands, Git worktrees and AI agents
- [Developer toolbar](docs/developer-toolbar.md): sign in as anyone, read the logs and start over with demo data
- [Accounts and sign-in](docs/accounts.md): set up an installation, sign in, change a profile or the settings, and
  manage superadmins
- [Spaces](docs/spaces.md): who can open a space, how to invite people and remove a manager, change the settings and read
  the journal, how to manage and visit the spaces, and how their data stays apart
- [Item types](docs/item-types.md): how managers describe what a space collects and the fields to fill in, how types share a
  field, how all this is stored, and how to add an icon or a kind of field
- [Interface](docs/design.md): build a page, add a text and use the colors
- [Emails](docs/emails.md): read, preview and add emails

## Contributing

Read [AGENTS.md](AGENTS.md) for the project's conventions and the workflow that AI agents follow. Run `ddev check`
before you open a pull request.

## License

Omnia is open source, under the [MIT license](LICENSE.md).
