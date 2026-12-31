# Omnia

Manage your collection of everything.

*Omnia* is Latin for "all things": the application is meant to catalogue any kind of collection. It is at its very
beginning, and has no features yet.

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

The first start compiles everything, which takes a few minutes; `ddev logs -f` shows the progress. Then open
<https://omnia.ddev.site>.

## Documentation

- [Development environment](docs/development.md): commands, Git worktrees and AI agents
- [Spaces](docs/spaces.md): how one installation keeps the data of several groups apart
- [Interface](docs/design.md): build a page, add a text and use the colors
- [Emails](docs/emails.md): read, preview and add emails

## Contributing

Read [AGENTS.md](AGENTS.md) for the project's conventions and the workflow that AI agents follow. Run `ddev check`
before you open a pull request.

## License

Omnia is open source, under the [MIT license](LICENSE.md).
