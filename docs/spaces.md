# Spaces

One installation serves several spaces, such as a family or a club, each at its own address: `/famille`, `/club`.

This page explains who can open a space, how people reach, join and leave it, how a manager is removed, how managers
change its settings and read its journal, how superadmins manage, visit and delete the spaces, how their data stays
apart, and how to run the database commands. A server needs a scheduler to
[erase the deleted spaces](#run-the-erasure). The rules to follow when you write code are in
[AGENTS.md](../AGENTS.md#spaces).

## Who can open a space

People open a space only if they are members of it, or superadmins who [visit](#visit-a-space) it. A member has a
[role](../src/models/membership.rs):

| | Reader | Member | Manager |
| --- | --- | --- | --- |
| See the whole space | Yes | Yes | Yes |
| Manage the items, once there are some | | Yes | Yes |
| Invite people and manage the members | | | Yes |
| Manage the [item types](item-types.md), their fields and the shared fields | | | Yes |
| Change the settings and read the journal | | | Yes |

A page of a space that the role doesn't allow answers 403. Who can open the space at all:

| Person | Open space | Closed space, or no space at this address |
| --- | --- | --- |
| Not signed in | The sign-in page | The sign-in page |
| Member | The space | "This space is closed", or a 404 if there is none |
| Superadmin who visits the space | The space, with the rights of a manager | The space too, or a 404 if there is none |
| Anyone else, other superadmins included | A 404 | A 404 |

A space that is [being deleted](#delete-a-space) answers like an address without a space, even to its members and
visitors.

The same answer for a space that exists and one that doesn't keeps anyone from finding out which spaces there are.

## Reach a space

After signing in, people go to the page that they asked for, or back to the invitation that they opened. Otherwise,
the home page of the main site, `/`, depends on their spaces:

| Person | Home page |
| --- | --- |
| Has a single space, which is open | That space opens at once |
| Has several spaces, or a single one that is closed | The list of their spaces. A closed one is marked "Closed" and doesn't open |
| Has no space | Says to ask a manager for an invitation |
| Superadmin | Their list, even with a single space, or the message above if they have none, and a link to **Administration** |

The list never shows a space that the person doesn't belong to, nor one that is being deleted. With several spaces,
**Change space** in the account menu leads back to it.

The interface names the current space only in the tab of its home page, in its settings and journal, on the page to
leave it, on the page that says that a [visit](#visit-a-space) is over, and on the page to answer a [request about a
manager](#remove-a-manager).

## Invite people

A manager opens **Members** in the menu, then gives an email and a role. The person gets an email, in the language of the
space, with a link to accept.

| Rule | Value |
| --- | --- |
| The link works for | 7 days, once |
| Sending it again, or inviting the same address again | Replaces the link: the previous one stops working |
| Sendings to an address | 5 an hour for a space |
| Sendings from a space | 30 an hour |

An expired invitation stays in the list, marked "Expired", until someone sends it again or cancels it. Someone who is
already a member can't be invited.

What the link shows depends on who opens it. Opening it changes nothing by itself, because some email programs open links
to check them.

| Person | What they do |
| --- | --- |
| Has no account | Gives their name. This creates the account and signs them in |
| Has an account, signed out | Signs in with a code first, then accepts. The link alone never opens an account, since it can be forwarded |
| Signed in with the invited address | Accepts |
| Signed in with another address | Signs out first |
| Has an address that another account [just left](accounts.md#change-the-email) | Waits until that account can no longer take it back |

While the space is closed, nothing is sent and nobody can accept. A link that hasn't expired works again once the space
reopens.

## Change a role, remove someone or leave

In **Members**, a manager changes the role of a member or a reader, or removes them. Both apply at the person's next
request. Removing a manager, or giving them a lower role, [takes more than one person](#remove-a-manager): a manager can't
undo on their own making someone a manager. Removing someone also cancels an invitation that still waits for their
address.

Anyone can leave, with **Leave the space** in the account menu, except the last manager. This holds even if two managers
leave at the same time: each change to the members of a space waits for the previous one.

A superadmin who isn't a member never appears in the list, even during a visit.

## Remove a manager

In **Members**, a manager asks another one to become a member or a reader, or to be removed. The person gets an email, in
the language of the space, and keeps their rights meanwhile.

| What happens | Effect |
| --- | --- |
| They accept | The change is made at once |
| They refuse, or don't answer within 7 days | They can no longer answer: a superadmin decides |
| A superadmin accepts or refuses | The change is made at once, or nothing changes |
| The person who asked cancels, even once it waits for a superadmin | The request ends |
| Either of the two leaves the space or is no longer a manager | The request ends |
| The superadmin who asked during a [visit](#visit-a-space) ends it | The request still waits. They can cancel it in another visit, or as a manager, but not as a reader or a member |
| That superadmin [loses their right](accounts.md#give-or-take-away-the-superadmin-right) | The request ends, unless they are also a manager of the space, or the space is being deleted |

- **The link of the email:** it has no secret. It asks to sign in, and only the person concerned can open it: anyone else
  gets a 404. Opening it changes nothing. The person can also answer from **Members**.
- **The answers:** the person who asked gets an email for each one. The person concerned gets one when they accept, and
  when a superadmin decides. Nobody gets one when a request is cancelled or ends.
- **The superadmins:** no email tells them that a request waits for them. The list of spaces in **Administration** shows
  how many requests each space has to decide, and the page of the space has the buttons.
- **The last manager:** nobody, not even a visitor, can ask for a change that would leave the space without a manager.
  This is checked again when the change is made, even by a superadmin.
- **A closed space:** nobody can ask, not even a visitor. For a request that already waits, the person can't answer, but
  the 7 days still pass. A superadmin can still decide, and the emails are still sent. The 7 days also pass while a
  space is being deleted.
- **Limits:** for each person in a space, one request at a time, and 5 requests an hour.

## Choose the language, on the first visit

The superadmin who creates a space chooses its language. Until a manager confirms that choice or changes it, the home
page of the space asks each manager to. One answer is enough for the space, and saving the settings counts
as a confirmation. Members, readers and visitors never see this step, and a visitor who saves the settings confirms
nothing.

## Change the settings

In **Settings**, a manager changes the name and the language of the space. The page shows the address, which only a
superadmin can [change](#manage-the-spaces). After a change of language, the page opens again at its address in the new
language.

## Read the journal

In **Journal**, a manager sees who did what in the space and when, the newest entry first, 25 a page. It names people as
they were called at that time.

It records when the space is created, changed, closed, reopened, deleted or restored, and every change to its members,
its invitations, the requests about its managers, its [item types](item-types.md), their fields and the shared fields,
but not a change of order. It also tells when a superadmin [visited](#visit-a-space) the space, and marks what they
changed. The entry is written just after the change, with another connection. If that fails, the change stays without
its entry, and the error is in the logs.

## Manage the spaces

A superadmin opens **Administration** in the account menu to list, create, change, close, reopen, delete and restore
spaces, and to decide about a manager who [doesn't agree](#remove-a-manager). There, a guest is sent to the sign-in page,
and anyone else gets a 404.

- **First manager:** creating a space asks for the email of its manager, who gets an invitation. Until someone accepts it,
  the page of the space can send it again, cancel it, or invite someone else instead. Then only the managers invite. The
  list shows the managers and the number of members, or the invitation that waits.
- **Address:** 2 to 40 characters: lowercase letters without accents, digits and hyphens. A hyphen can't come first or
  last. It can't be the first word of a page of the main site, like `login`, nor start with a path of the server, like
  `build` or `up`. Two spaces can't have the same address, even when one is closed.
- **Change of address:** the old address stops working. It doesn't redirect.
- **Change of language:** the pages of the space switch to it. Where an address has fixed words, they change too, and
  links with the words of the other language redirect to the same page.
- **Closing:** the space keeps its data and its members, and can be reopened.

## Visit a space

To help in a space without joining it, a superadmin presses **Enter** in **Administration**. They then have the rights
of a manager, even in a closed space, without appearing among its members. A banner on every page of the space says that
they are visiting it, with **Leave**, which goes back to the administration.

A superadmin who is a member of the space opens it with their own role, without a visit. They only visit it when it is
closed, with the rights of a manager, and they stay in the list of members.

| A visit ends when | What the superadmin sees |
| --- | --- |
| They press **Leave** | The administration |
| An hour has passed | At their next request in the space, once: a page that says that the visit is over. That request changes nothing |
| They enter another space | The other space |
| They are a member, and the space reopens. Or they join it | The space, with their own role |
| They [lose the superadmin right](accounts.md#give-or-take-away-the-superadmin-right) | The same as without a visit: a 404, unless they are a member |

- **The account, not the browser:** the visit works wherever the superadmin is signed in, and signing out doesn't end
  it.
- **Entering the same space again** continues the visit, without a new hour. Leave first to get one.
- **In the journal:** its start and its end, with the reason it ended. What the superadmin changes in the pages of the
  space has the mark "During a visit". What they change in **Administration** doesn't, even during a visit.
- **The end after an hour:** nothing watches the clock. The end is written in the journal when someone opens it, before
  the next entry, or when the superadmin comes back to the space, leaves it, enters another one or loses their right,
  always with the time when the hour passed.
- **What a visitor can't do:** [confirm the language](#choose-the-language-on-the-first-visit), which belongs to the
  managers, and leave the space for good, even as a member. To remove a manager, they follow the
  [same steps](#remove-a-manager) as a manager.

## Delete a space

To delete a space, open it in **Administration** and type its name. It disappears at once, but nothing is erased for
30 days:

| | During the 30 days | After |
| --- | --- | --- |
| Its pages | Like an address without a space: the sign-in page for a guest, a 404 for anyone else | The same |
| Its address | Still taken | Free |
| In **Administration** | "Being deleted", with the date of the erasure. It can only be restored | Gone |
| Its data and its members | Kept | Erased. The accounts remain |
| Its invitations | Kept, but their links don't work and none is sent | Erased |
| Its queued jobs | Dropped when their turn comes, even if the space is restored later | Erased |

Its managers get an email when it is deleted, with the date, and another if it is restored. Restoring gives the space
back as it was, open or closed. It can be restored for 30 days to the minute, and the first daily run after that erases it,
so up to a day later. The date shown is in UTC.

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

The erasure covers the files on every disk, the rows of every table, the queued and failed jobs, emails included, and
the `database` cache. In another cache store, like Redis, the values stay until they expire. An S3 disk without a bucket is skipped.

## How the data stays apart

PostgreSQL itself keeps the rows of each space apart, with
[row-level security](https://www.postgresql.org/docs/current/ddl-rowsecurity.html). It doesn't apply it to superusers,
so the application connects with an ordinary role, and refuses to open a space with any other:

| Role | Used by | Rights |
| --- | --- | --- |
| `omnia` | The application and its tests (`DATABASE_URL`) | Owns the database. `CREATEDB`, because tests create databases |
| `db` | `bin/create-db-role` and one test (`DATABASE_ADMIN_URL`), `ddev psql` | Superuser: it sees the rows of every space |

`bin/create-db-role` creates the `omnia` role. DDEV runs it at each start, and CI before the checks.

The memberships, the invitations, the requests about managers and the visits are read outside a space, so PostgreSQL
doesn't protect them. Only [`src/actions/visits.rs`](../src/actions/visits.rs) reads and writes the visits. Only
[`src/actions/memberships.rs`](../src/actions/memberships.rs) and its `invitations` and `manager_requests` modules read
and write the other tables. All of them do it for a given space or user.

## Database commands

`migrate`, `migrate:fresh` and `db:seed` need `--database postgres`: outside a space there is no default connection, so
that no code reaches the database without saying where it runs.

To try the spaces `/famille` and `/club`, use the demo data of the
[developer toolbar](developer-toolbar.md#demo-data).
