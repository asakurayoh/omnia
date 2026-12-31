# Developer toolbar

In development, a round button at the bottom right of every page opens shortcuts to get to the case you want to see. It
exists only when `APP_ENV` is `local`.

## Shortcuts

| Shortcut | What it does |
| --- | --- |
| Status | Shows the space, the user, their role, or "Visitor" during a [visit](spaces.md#visit-a-space), and the language of the page |
| Get the setup token | Until the [setup](accounts.md#set-up-a-new-installation) is done, shows its token, to copy |
| Replace the token | Makes a new setup token: the previous one stops working |
| Get the sign-in code | While this browser waits for a sign-in code, replaces the code and shows the new one. An address without an account has none |
| Sign in as | Signs in at once as any user |
| Change my role | On a page of a space that the user belongs to, gives them another role in it at once. It skips the usual rules, so the space can end up without a manager, and writes nothing in the journal. A role other than manager also ends the [requests](spaces.md#remove-a-manager) about them and those that they made |
| Make the hour of the visit pass | On a page of the space, during a [visit](spaces.md#visit-a-space), ends its hour: the next page of the space says that the visit is over |
| Open a space | Lists every space, except those being deleted. One that the user is neither a member nor a visitor of answers 404, as for anyone |
| Make the 30 days pass | For each space [being deleted](spaces.md#delete-a-space), erases it at once, as the daily task would |
| Emails | Opens Mailpit, or the [email previews](emails.md#preview-an-email) |
| Open the latest link received | Opens the latest link to follow, such as an invitation, a confirmation or a request about a manager, found in the 20 latest emails of Mailpit |
| Make the latest invitation expire | Ends the validity of the latest [invitation](spaces.md#invite-people) that still works, whatever its space |
| Make the 7 days of the latest request about a manager pass | Hands the latest [request](spaces.md#remove-a-manager) that a manager can still answer to the superadmins, whatever its space |
| Logs | Shows the 100 latest entries, with a lowest level and a search. Press an entry for its details |
| Demo data | Erases everything, then creates the [demo data](#demo-data) |
| Reset | Erases everything and goes back to the [setup](accounts.md#set-up-a-new-installation) |
| Hide | Hides the button until the browser closes the tab |

Alt+Shift+D brings the button back and goes to it, even above an open dialog, which the Tab key can't leave. Inside
the toolbar, Escape closes its menu.

"Demo data" and "Reset" ask for a confirmation. They erase the local database and the files of the `local` and `public`
disks. They refuse when `DATABASE_URL` names another computer, or when `DB_WRITE_URL` is set, but can't recognize a
tunnel: the confirmation shows the name of the database.

Laravel's own error page, which shows the details of a failure, doesn't have the toolbar.

## Demo data

| User | Superadmin | `/famille`, in French | `/club`, in English |
| --- | --- | --- | --- |
| `ann@example.com` | Yes | | |
| `sam@example.com` | | Manager | Reader |
| `lou@example.com` | | Member | |
| `kim@example.com` | | Manager | Manager |

The managers of `/club` still have to [choose its language](spaces.md#choose-the-language-on-the-first-visit). The journal
of `/famille` has a few entries, with a visit of Ann.

`/famille` has three [item types](item-types.md), with their genders, and `/club` has two. "Livres" has a
[field](item-types.md#manage-the-fields-of-a-type) of each kind. It [shares](item-types.md#share-a-field-between-types)
"Emplacement" with "Disques": required in the first, optional in the second. The three other types only have the field
for the name.

Two invitations to `/famille`, as a reader, also wait: `alex@example.com`, and `max@example.com`, which expired. No email
was sent for them: use "Send again" to get a link.

In `/famille`, Sam also asked Kim to become a member. No email was sent: sign in as Kim and open **Members** to answer.

The main site is in French. This command gives the same data, and keeps the uploaded files:

```sh
ddev laravel migrate:fresh --seed --database postgres
```

To add demo data, change `database/seeders/mod.rs`. The command creates everything in one transaction, which the
connection of a space can't see: write the rows of a [table that belongs to spaces](../AGENTS.md#spaces), like the
journal, in `db::after_commit`.

## Logs

In the `local` environment, the server and the queue worker also write their logs as JSON in `storage/logs`, one file a
day, for two days. `LOG_LEVEL` in `.env` sets the lowest level that they keep. The toolbar leaves out the requests under
`/_dev/`, except their warnings and errors.

## Tests that drive a browser

The button stays hidden in a browser driven by a tool like Playwright. To show it, add `?developer-toolbar` to the
address of the first page.

## Add a shortcut

1. Add its handler to `src/http/handlers/dev/` and its route to `src/routes/dev.rs`, under `/_dev/`. A test checks that no
   route of this file exists outside `local`.
2. Add its request to `resources/js/dev/requests.ts`, then its button to `resources/js/dev/developer-toolbar.tsx`.
   Write its texts as [Add a text](design.md#add-a-text) says, with `useDocumentTranslate()` instead of `useTranslate()`.
3. Test it in `tests/developer_toolbar.rs`, and add it to the table above.
