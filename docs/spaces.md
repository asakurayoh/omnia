# Spaces

One installation serves several spaces, such as a family or a club, each at its own address: `/famille`, `/club`.

This page explains how their data stays apart, and how to run the database commands and create sample spaces. The rules
to follow when you write code are in [AGENTS.md](../AGENTS.md#spaces).

## How the data stays apart

PostgreSQL itself keeps the rows of each space apart, with
[row-level security](https://www.postgresql.org/docs/current/ddl-rowsecurity.html). It doesn't apply it to superusers,
so the application connects with an ordinary role, and refuses to open a space with any other:

| Role | Used by | Rights |
| --- | --- | --- |
| `omnia` | The application and its tests (`DATABASE_URL`) | Owns the database. `CREATEDB`, because tests create databases |
| `db` | `bin/create-db-role` and one test (`DATABASE_ADMIN_URL`), `ddev psql` | Superuser: it sees the rows of every space |

`bin/create-db-role` creates the `omnia` role. DDEV runs it at each start, and CI before the checks.

## Database commands

`migrate`, `migrate:fresh` and `db:seed` need `--database postgres`: outside a space there is no default connection, so
that no code reaches the database without saying where it runs.

To create the spaces `/famille` and `/club` and try them, once the [setup](accounts.md) is done:

```sh
ddev laravel db:seed --database postgres
```
