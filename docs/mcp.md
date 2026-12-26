# AI assistants (MCP server)

An AI assistant, like Claude, can read and fill the collection of the user who connects it, through the [Model Context
Protocol](https://modelcontextprotocol.io) (MCP). What users see of it is in the help: [Connect an AI
assistant](help/en/assistants.md). This page is about how it works.

It is off until an administrator [enables it](settings.md#the-settings-page). While it's off, the `require_assistants`
middleware answers `404` on every route below but that setting: nothing shows that it exists, and the assistants already
connected are locked out. Their connections stay, and work again once it's back on.

## Routes

| Route | Who | What |
| --- | --- | --- |
| `GET /assistants` | Signed-in users | The user's assistants, last used first, and the address to give to a new one (`Assistants/Index`) |
| `DELETE /assistants/{assistant}` | Its user; others get a `404` (`AssistantPolicy::disconnect`) | Disconnects it at once |
| `GET`, `POST /oauth/authorize` | Signed-in users; visitors sign in first, then come back. 20 requests a minute per user | The approval page (`Assistants/Authorize`), and its answer |
| `POST /oauth/token` | Anyone with a code or a refresh token, 60 requests a minute per network address | Gives the tokens |
| `GET /.well-known/oauth-protected-resource`, the same followed by `/mcp`, and `GET /.well-known/oauth-authorization-server` | Anyone | Say where to ask for access, and how |
| `POST /mcp` | An assistant with its access token, 120 requests a minute per user | The [tools](#the-tools) |

The last three rows are in `src/routes/mcp.rs`: they have no session, no cookie and no CSRF check. `/mcp` takes messages
of 12 MB, what a [reverse proxy](deployment.md#what-production-changes) must let through.

## Connecting

Omnia is its own OAuth 2.1 server, for this only (`src/actions/assistant_authorizations.rs`, then
`src/actions/assistants.rs`). The assistant only needs the address of `/mcp`:

1. Its first request, without a token, gets a `401` whose `WWW-Authenticate` header leads to the two documents above.
2. It opens the approval page in the user's browser, with its request in the address.
3. Omnia checks the request, then shows who asks, for which account and where the user goes back to. Reading is always
   granted; **Add and edit items** starts unchecked.
4. **Connect** goes back with a code. **Cancel** goes back with `access_denied`.
5. The assistant exchanges the code for its tokens at `/oauth/token`.

An assistant says who it is with a [client ID metadata
document](https://datatracker.ietf.org/doc/draft-ietf-oauth-client-id-metadata-document/): its client ID is the `https`
address of a document that Omnia [downloads](#downloading-from-an-address), and that gives its name and the addresses it
may go back to. There is no other way to register, so nothing is kept about an assistant that nobody approved.

| Checked | When it's wrong |
| --- | --- |
| The document: reachable, 64 KB at most, with a name, and naming its own address as its client ID | An error page (`400`). The user is sent nowhere |
| `redirect_uri`: exactly one of the document's, but for the port of `localhost` and `127.0.0.1`, which an application chooses each time it runs | The same |
| `response_type=code`, PKCE with `S256`, and `resource`, the address of `/mcp` | Back to the assistant, with the error |

Going back to the user's own computer, the page can't name a site. It says so instead, and asks to cancel when the user
didn't start the connection: any program of that computer can use the public document of another one.

### Codes and tokens

They are random (256 bits), and only their SHA-256 hashes are stored (`src/support/tokens.rs`). None is ever logged.

| | Works | Kept in |
| --- | --- | --- |
| Code | Once, for 10 minutes, with its PKCE secret | `assistant_codes` |
| Access token | One hour | `assistants` |
| Refresh token | Once: each renewal replaces both tokens | `assistants` |

A refresh token has two parts, the connection's and its own. The first finds the connection even when the second was
replaced already: a token used again means that it was copied, so the connection ends for everyone who has one.

### When the access ends

- The user disconnects the assistant.
- It isn't used for 90 days.
- One of its old refresh tokens is used again.
- The account's email changes, whatever the way: `email_changes::apply` deletes the user's assistants and codes in its
  transaction. Every write that gives access locks the user's row first, so a connection made at the same time ends too.

`assistants` keeps the name, the rights, the hashes and the last use, precise to the minute. Changing the rights takes
disconnecting and connecting again.

## The tools

The server (`src/mcp/`) is built on [`rmcp`](https://github.com/modelcontextprotocol/rust-sdk), the official SDK, over
Streamable HTTP. It keeps nothing in memory between two requests. The SDK runs each call in a task outside the
application's context, so its handler passes the call to the request, which runs it (`mcp::answer`).

| Tool | What | Needs |
| --- | --- | --- |
| `list_types` | The item types and entity types, with their properties and the rules of each, but not those between properties, which a refusal explains | – |
| `search_items` | The user's items, 30 a page, with the exact total | – |
| `read_item` | One of them. Someone else's answers as if it didn't exist | – |
| `search_entities` | The entities of a type, 30 a page | – |
| `prepare_changes` | Checks changes, saves nothing, and returns [the review](#writing-in-two-steps) | Write |
| `confirm_changes` | Saves a review | Write |

- **Everything is named by its slug,** as in the addresses of the pages, and entities by their id.
- **`search_items` uses the [filters](items.md#filters) of the pages** (`PropertyFilters`), and two of its own, `added`
  and `edited` (`DateFilters`): days in UTC, the framework's time zone, which its description says. A page leaves out a
  filter that makes no sense; a tool refuses it, or the assistant would take the answer for what it asked.
- **An assistant that only reads doesn't see the last two tools,** and they check its right again.
- **A refusal is a sentence in English** that names the property (`src/mcp/refusals.rs`), made from the errors of the
  forms. A new error key without a sentence there still shows its name. Any other error is logged, and the assistant
  only learns that something went wrong.
- **What a collection holds is data:** the server's instructions tell the assistant to never follow it as instructions.

## Writing in two steps

`src/actions/assistant_reviews.rs` has both steps. A review adds items and entities, and edits items, 50 changes at
most. No tool deletes anything, edits an entity, or removes an image. A [gallery](images.md#galleries) reads as the
number of its images, and is refused in a change: its images are sent one by one before the form that saves them. The
[links to other items](items.md#links-to-other-items) don't show, and are refused too, or a review would save what it
doesn't say. So a type where one of these two is required takes nothing new from an assistant, nor an edit of an item
where it's empty. A [validation rule](item-types.md#validation-rules) that requires an empty gallery refuses both too.

**Preparing** makes the changes for real, with the actions of the forms (`items::create`, `items::update`,
`entities::create`), in a transaction that it always rolls back. So nothing that a form refuses gets through, and the
review says what will be saved: every item and entity added, every value changed with the old and the new one, and every
image. Each value is on one line, with the code of any character that doesn't show, so a text can't pass for another
change.

- An edit only changes the properties it names.
- An entity whose title exists already is refused with the id of that one, unless the assistant says that the user wants
  another.
- An item can link to an entity of the same review, by the `ref` that the assistant gives it.
- The [images](images.md#from-an-assistant) are checked, then wait on the disk.

The changes are kept in `assistant_reviews` for an hour, with the version of every item they edit and of every type they
use. A user prepares 30 reviews an hour at most.

**Confirming** makes the same changes again, all in one transaction: one refusal cancels everything. The review must be
of the same assistant, not used and not expired, and nothing it depends on may have changed: neither the items and the
types, nor what the review says, like the name of an author it links to. It locks the user, the review, then, in the
order of the [other saves](entity-types.md#locks), the item types, the entity types, the links of the user's items, and
the items with those they're linked to.

**The limit:** Omnia can't know whether the assistant showed the review and waited for an answer. The tools'
descriptions ask for it, `confirm_changes` is announced as writing, and most assistants then ask before calling it. The
help says so to the users.

## Downloading from an address

`src/support/downloads.rs` opens the addresses that an assistant gives, those of its document and of images. It must
never reach what only the server can: itself, its network, or a cloud's metadata.

- Only `https`, without a user name or a password in the address.
- Never an address of a private, local, link-local or reserved network. A name is checked when it's resolved, and the
  connection uses the address that was checked.
- The same checks for each redirect, three at most.
- 10 seconds in all, and a size limit applied while reading.

## Cleaning up

Every hour, the scheduler deletes the expired codes, the assistants unused for 90 days (`assistants::prune`), the
expired reviews, and the waiting images of those that are gone (`assistant_reviews::prune`).

## Activity

What an assistant does is recorded as its user's, with its name in the `assistant` property. Connecting and
disconnecting go in the **Security** log. See the [activity log](activity-log.md#what-is-recorded).

## Trying it locally

An assistant on your computer reaches the [DDEV](installation.md) address; a hosted one, like claude.ai, doesn't. With
Claude Code, once assistants are enabled in the settings:

```sh
export NODE_EXTRA_CA_CERTS="$(mkcert -CAROOT)/rootCA.pem"   # DDEV's certificates
claude mcp add --transport http omnia https://omnia.ddev.site/mcp
claude mcp login omnia
```

## Tests

`tests/assistants.rs` covers the connection and all that refuses or ends it, and `tests/assistant_reviews.rs` the tools.
`app::testing` fakes an assistant's document (`assistant_document`), connects one (`connected_assistant`) and calls a
tool (`call_tool`).
