# Spaces

One installation serves several spaces, such as a family or a club, each at its own address: `/famille`, `/club`.

This page explains who can open a space, how superadmins manage them, how their data stays apart, and how to run the
database commands. The rules to follow when you write code are in [AGENTS.md](../AGENTS.md#spaces).

## Who can open a space

People open a space only if they are members of it, with a role: `manager`, `member` or `reader`. The
[roles](../src/models/membership.rs) don't limit anything yet.

| Person | Open space | Closed space, or no space at this address |
| --- | --- | --- |
| Not signed in | The sign-in page | The sign-in page |
| Member | The space | "This space is closed", or a 404 if there is none |
| Anyone else, superadmins included | A 404 | A 404 |

A space that is [being deleted](#delete-a-space) answers like an address without a space, even to its members.

The same answer for a space that exists and one that doesn't keeps anyone from finding out which spaces there are.

There is no page to add members yet: the [demo data](developer-toolbar.md#demo-data) comes with some.

## Manage the spaces

A superadmin opens **Administration** in the account menu to list, create, change, close, reopen, delete and restore spaces. There, a guest
is sent to the sign-in page, and anyone else gets a 404.

- **Address:** 2 to 40 characters: lowercase letters without accents, digits and hyphens. A hyphen can't come first or
  last. It can't be the first word of a page of the main site, like `login`, nor start with a path of the server, like
  `build` or `up`. Two spaces can't have the same address, even when one is closed.
- **Change of address:** the old address stops working. It doesn't redirect.
- **Change of language:** the pages of the space switch to it. Where an address has fixed words, they change too, and
  links with the words of the other language redirect to the same page.
- **Closing:** the space keeps its data and its members, and can be reopened.

The journal of the space records when it is created, changed, closed, reopened, deleted or restored. The entry is written just after the
change, with another connection. If that fails, the change stays without its entry, and the error is in the logs.

## Delete a space

To delete a space, open it in **Administration** and type its name. It disappears at once, but nothing is erased for
30 days:

| | During the 30 days | After |
| --- | --- | --- |
| Its pages | A 404 for everyone | A 404 for everyone |
| Its address | Still taken | Free |
| In **Administration** | "Being deleted", with the date of the erasure. It can only be restored | Gone |
| Its data and its members | Kept | Erased. The accounts remain |
| Its queued jobs | Dropped when their turn comes, even if the space is restored later | Erased |

Its managers get an email when it is deleted, with the date, and another if it is restored. Restoring gives the space
back as it was, open or closed. Once the date has passed, it is too late, even if the erasure hasn't run yet. Dates are
in UTC.

### Run the erasure

The `spaces:erase` command erases the spaces whose date has passed. The scheduler runs it every day at 08:00 UTC, so the
server must run the scheduler every minute:

```cron
* * * * * cd /path/to/omnia && ./omnia schedule:run
```

In development, nothing runs the scheduler. Use the [developer toolbar](developer-toolbar.md#shortcuts) to erase a space
without waiting, or run `ddev laravel spaces:erase` for those whose date has passed.

If a space can't be erased, the others still are, the error is in the logs, and the command exits with 1. The next run
starts that space again. An interrupted run is harmless too, because the space itself is erased last.

The erasure covers the files on every disk, the rows of every table, the queued and failed jobs, and the `database`
cache. In another cache store, like Redis, the values stay until they expire. An S3 disk without a bucket is skipped.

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

To try the spaces `/famille` and `/club`, use the demo data of the
[developer toolbar](developer-toolbar.md#demo-data).
