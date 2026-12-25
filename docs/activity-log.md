# Activity log

The activity log records who did what: sign-ins and sign-outs, connected AI assistants, users and their email changes, settings
changes, changes to item types, entity types and their properties, and the items and entities users add, edit and delete. Users with the
`view activity log` permission read it on [`/activity-log`](#the-page), and every user reads the changes of their own
items, and of any entity, in its [history](#the-history-of-an-item-or-an-entity). Entries are kept for a year, those of
items and entities [as long as these exist](#retention).

It is built on [`spatie-laravel-activitylog`](https://spatie.be/docs/laravel-activitylog-rust/v1/introduction), whose
provider is registered in `src/app.rs`. The package owns the `activity_log` table, its migration and its `Activity`
model.

## What is recorded

Each entry belongs to a log, one of the page's [filters](#the-filters) (`LogName` in `src/models/activity.rs`):

| Log | Event | When | Recorded by |
| --- | --- | --- | --- |
| `security` | `signed_in` | A code or a Google account signs a user in; `method` is `code` or `google` | `actions::security_log` |
| `security` | `signed_out` | **Log out** | `actions::security_log` |
| `security` | `email_change_requested`, `email_change_cancelled` | A user asks to [change their email](profile.md), or cancels the change | `actions::email_changes` |
| `security` | `email_change_confirmed`, `email_change_reverted` | The confirmation link, or the "It wasn't me" link, changes the email; the user is signed out everywhere, and their AI assistants are disconnected without an entry of their own | `actions::email_changes` |
| `security` | `email_replaced` | [`user:email`](profile.md#from-the-command-line) gives a user another address; the same follows | `actions::email_changes` |
| `security` | `assistant_connected`, `assistant_disconnected` | A user connects or disconnects an [AI assistant](mcp.md), or Omnia ends its access, but for a change of email; `name` and `can_write`, and a `reason` when the user didn't ask: `token_reused` or `unused`, the latter by **[Console]** with the name of its `user` | `actions::assistants` |
| `users` | `updated` | A user is renamed, chooses another [theme](profile.md#the-theme) or [picture](profile.md#the-picture), or changes the visible area of their image, or their Google account is linked | `User` model events; `actions::profile_pictures` for the picture |
| `settings` | `updated` | The language, the Google client or whether [AI assistants](mcp.md) are enabled changes | `Setting` model events; `actions::google_credentials::forget` when Google is turned off |
| `item_types` | `created`, `updated`, `deleted` | A type or a property is created, changed or deleted, a type's properties included; a type's `updated` entry covers its header, its sort title, its card layout and its validation rules too | `ItemType` and `ItemTypeProperty` model events |
| `item_types` | `shared_property_added`, `shared_property_removed` | A [shared property](item-types.md#shared-properties) is added to a type or removed from it; the entry is about the type. A property of a type that becomes shared has an `updated` entry instead | `ItemTypeProperty` model events, renamed by `before_activity_logged` |
| `item_types` | `created`, `updated`, `deleted`, `unshared` | A shared property is created, changed for every type, deleted or no longer shared; the types get no entry of their own, unless the change takes something out of their header, their sort title, their card or their validation rules (`updated`) | `SharedProperty` model events for `created` and `deleted`; `actions::shared_properties` |
| `item_types` | `reordered`, `properties_reordered` | The types, or a type's properties, get a new order | `actions::item_types` |
| `entity_types` | The same events as `item_types`, except those of shared properties | The same changes, to [entity types](entity-types.md) | `EntityType` and `EntityTypeProperty` model events; `actions::entity_types` for the new orders and for a change of the definition |
| `items` | `created`, `updated`, `deleted` | A user adds, edits or deletes an [item](items.md) of their collection; only its `values` are logged, and whether its image was added, replaced or removed | `actions::items` |
| `entities` | `created`, `updated`, `deleted` | A user adds or edits an [entity](entities.md), or someone who manages entity types deletes one; only its `values` are logged, and whether its image was added, replaced or removed | `actions::entities` |
| `entities` | `merged` | Someone who manages entity types [merges two entities](entities.md#merging-two-entities); the entry is about the one kept | `actions::entities` |

Each entry has:

- **Its author (the causer):** a user, or **[Console]**, the only other `Author` (`src/models/activity.rs`). Every entry
  the application writes has one; one written outside an attributed request or command would show **[Unknown]**:
  - On authenticated routes, the `attribute_activity` middleware attributes everything the request records to the
    signed-in user, model events included.
  - A sign-in and a Google account's linking are their user's, since nobody is signed in yet. So are the steps of an
    email change, the links' included: using one proves control of the address it was sent to. An email replaced by
    `user:email` (`email_replaced`) is the console's, since its user proved nothing.
  - What the console commands (`google:configure`, `google:disable`, `user:email`) record is by **[Console]**, through
    `activity_log::as_author`.
- **The changes,** for model events: the values before (`old`) and after (`attributes`), limited to the columns that
  changed. A creation records the new values, a deletion the last ones.
- **Properties.** Item type, entity type, property and user entries keep the subject's `name` (a type's plural, a
  property's label, a user's name), so the log names it even once it's renamed or deleted; an entry about a type that
  gets or loses a shared property keeps the property's label instead. A user entry also keeps their `email` and, when
  their image changes, what happened to it (`image`: `added`, `replaced` or `removed`). A property also keeps its
  `item_type_id` or `entity_type_id`, and the page names its type while the type exists. A deleted type's entry keeps
  the number of its items or entities deleted with it (`items`, `entities`), and the entry of an entity type that no
  longer allows an image, the number of images deleted (`images`). The entry of a property that no longer [associates
  the same value](item-types.md#deleting-the-values) with its entities keeps the number of items, or of entities, that
  lost theirs (`values_deleted`), and so does that of a deleted [gallery](item-types.md#deleting-a-gallery). The
  `unshared` entry of a shared property keeps the names of the types that got their own (`item_types`). An item or
  entity entry keeps its type's `item_type_id` or `entity_type_id`, `singular` and `gender`, and the `labels` of its
  properties by id, so it names its type and the changed values once the type or its properties are renamed or gone (see
  [items](items.md#activity-log)). It also keeps the `title` the item or entity has after the change, `null` when it's
  untitled, what happened to the `image` (`added`, `replaced` or `removed`) and how many images each gallery gained and
  lost (`galleries`), never the images themselves, the titles of the `entities` it links to, as they were, and the label
  and kind of the values associated with them (`link_values`), the ids of its date properties (`dates`), whose values
  the page shows in words, and the [links to other items](items.md#activity-log) that changed, with their titles
  (`links` and `items`). The `merged` entry has [properties of its own](entities.md#activity-log) instead. Sign-in and
  sign-out entries keep the `ip`. Email change entries are about their user, with the `old_email` and the `new_email`; a
  confirmed, reverted or replaced email also says whether its Google account was unlinked (`google_unlinked`).
- **The assistant,** for what an [AI assistant](mcp.md) does: `mcp::answer` runs the calls in
  `activity_log::through_assistant`, which adds its name, as `assistant`, to every item's and entity's entry. The author
  stays its user.

Some things are never recorded:

- **Secrets.** A settings entry never holds the Google client secret: it gets `google_secret_changed: true` instead.
- **Setup,** its tokens included, and **the demo data,** from the [dev toolbar](dev-toolbar.md) or `db:seed`:
  `setup::complete` and `demo_data` run in `spatie_activitylog::without_logging`, which silences both model events and
  explicit entries.
- **The dev toolbar's shortcuts,** **Sign in as** included: the `skip_activity_log` middleware runs its routes in
  `without_logging` too. What a user does once signed in with it is recorded as usual.
- **Refused sign-ins,** which go to the [server's logs](#refused-sign-ins).
- **Writes without model events:** bulk queries, raw SQL, the database's cascades and `laravel::model::without_events`.
  This is why removed properties, and the properties of a deleted type, are deleted one by one rather than by the
  database, and why reordering logs its own entry. The items or entities of a deleted type go by the foreign key's
  cascade: the type's entry gives their number instead of an entry each. So does the entry of an entity type that no
  longer allows an image, for the images deleted, and that of a property, for the values associated with entities.
- **A user's email in the `users` log:** the email change entries say more. The email links and `user:email` change the
  address with `spatie_activitylog::without_logging`, so that it isn't logged twice.
- **The settings row's creation,** which happens the first time it's read (`ActivityModel::events_to_be_recorded` keeps
  only updates).
- **The new title, subtitle or place in the lists of an item or an entity when its type's header or sort title, or an
  [entity it depends on](entities.md#titles-made-of-other-entities), changes:** the entry of that change says it all.
- **The [order that a user chooses](items.md#what-each-user-chose) for a list, and whether they see it as a [list or a
  grid](items.md#list-or-grid):** they change only what that user sees, and as often as they like.
- **What a [merge](entities.md#merging-two-entities) does to the items and entities that used the entity deleted,** and
  its deletion: the `merged` entry gives their numbers.
- **The [views](items.md#views) that a user saves, renames or deletes:** nobody else sees them, and they change no item.
- **An update of the [table of ISBNs](item-types.md#updating-the-table),** and the titles it changes: what people
  entered stays the same.
- **The links that items lose when a [type is deleted](item-types.md#deleting-a-type):** its entry gives the number of
  its items, not of those that linked to them.
- **Positions** in the changes: a new order gets its own entry instead.
- **A new order of the images of a gallery,** and an image sent for one until its form is saved.
- **Sign-ins from a "remember me" cookie,** and a Google account chooser cancelled by its user.
- **Roles,** which change outside the `users` table, and only at setup and from the command line for now.

The `2026_12_23_000001_delete_activities_no_longer_recorded` migration deletes for good the entries that an older version
recorded for setup, the dev toolbar's shortcuts and refused sign-ins. It keeps the language chosen during setup, recorded
as the administrator's, and the demo data loaded by `db:seed`, recorded as **[Console]**: nothing tells them apart from
other entries.

### Refused sign-ins

A wrong or expired code, or a Google account that is outside the Workspace domain or unknown, writes one warning in the
server's logs (`security_log::sign_in_refused`), with the email that was tried, the method, the reason and the network
address, never the code:

```text
WARN request{method="POST" path="/login" …}: app::actions::security_log: Sign-in refused email="ada@example.com" method=Code reason=CodeInvalid ip=203.0.113.7
```

The reason is `CodeInvalid`, `GoogleDomain` or `GoogleUnknown`. Visitors can't fill the logs: each network address, or
`/64` network for IPv6, gets at most 20 lines an hour, whatever the email tried, and once an email address has had 5
wrong codes in an hour, its next attempts are refused without a line.

## The page

`/activity-log` (`activity_log::index`) needs the `view activity log` [permission](permissions.md), which `admin` has
(`ActivityLogPolicy::view`); others get a `403`.
The **Activity** link sits after **Settings** in the application's header, for those with the permission.

The entries are in a list grouped by day, newest first, 50 a page, with **Previous** and **Next** links under it. A day
cut by the pagination shows its date again on the next page. Days and times are in the browser's time zone.

### The filters

The filters are in the frame of every filtered list, `FilteredList` (see the [design rules](design.md#filters)). An entry
must match them all:

| Filter | In the address | Matches |
| --- | --- | --- |
| **Log** | `log=items` | The entries of that [log](#what-is-recorded) |
| **Type** | `type=<id>`, of an item type or an entity type | What happened to its items or entities, to the type itself and to its properties |
| **Action** | `action=added`, `edited`, `deleted` or `other` | The entries whose [icon](#how-an-entry-is-shown) has the color of that action; `other` is any other event, or none |
| **Author** | `author=<user id>`, or `author=console` | What they did |
| **Date** | `date=2026-12-18`, or `from=2026-12-01`, `to=2026-12-18` or both, with `tz=America/Toronto` | That day, or from one day to the other, both included, in that time zone |

`ActivityFilters` (`src/models/activity_filters.rs`) reads them and gives the query of `ActivityEntry::page`. A value that
makes no sense or a type that is gone is ignored, never an error, and the page links leave it out. The id of a user who is
gone still filters: the page calls them a deleted user.

- **A type** matches the `item_type_id` or the `entity_type_id` of an entry's [properties](#what-is-recorded), or its
  subject. The type that a property links to is in the changes, so the entry isn't listed under it; nor is an item under
  the types of the entities it links to. The entries about a [shared property](item-types.md#shared-properties) itself
  are under no type, since it belongs to none. What changes in one type only is under that type, like adding the
  property, removing it or making it required.
- **An action** groups events. The server filters by them (`ActivityAction`) and the page colors them (`actionOf`), so
  `tests/fixtures/activity-actions.json` lists every recorded event with its action, and the tests of both sides check it.
- **A day** goes from its start to the start of the next one, so it's complete when the clocks change. The page sends the
  browser's time zone with the dates, so that a bookmark gives the same list elsewhere. Without `tz`, or with an unknown
  one, it's UTC. With `date`, `from` and `to` are ignored.

On the page, `resources/js/lib/activity-filters.ts` turns the fields into the address and back, and `useFilterDrafts`
applies them, as for the [items' filters](items.md#the-filters-on-the-page).

### How an entry is shown

The server sends events and properties, never sentences: the page words them in the application's language, with the
components of `resources/js/components/activity-log/`:

| File | What |
| --- | --- |
| `days.tsx`, `entries-by-day.ts` | `Days`, the groups by day, around whatever shows an entry, and the function that makes them |
| `entry.tsx` | `Entry`, one entry: its icon, a `heading` given by the page or the dialog, its time and its details |
| `activity-entry.tsx` | `sentenceOf` and `tagOf`, the heading of the log's page, and `details`, what changed |
| `history-dialog.tsx`, `history-button.tsx` | `HistoryDialog`, [the history of an item or an entity](#the-history-of-an-item-or-an-entity), and `HistoryButton`, which opens it |
| `author.ts` | `authorName`, what an author is called |
| `action.ts` | `actionOf`, the action of an event, which is also a [filter](#the-filters), and the color and the icon it gives |
| `change.tsx`, `diff.ts` | `Change`, which shows a value's old and new parts, and the functions that compare them |

- **The heading** is a sentence that starts with the author, then a tag: “Demo User added **Dune** `Book`”. An item or
  an entity without a title is “Untitled book”; in an entry recorded before the titles were kept, which has no `title`
  at all, it is “an item” or “an entity”. An event without a sentence shows its log and its name.
- **The icon** has the color of the entry's action: `created` is green, `updated` blue, `deleted` red, and every other
  event gray. A type that gets or loses a shared property (`shared_property_added`, `shared_property_removed`) gets or
  loses a property of its own: green or red. `actionOf` decides it, and the [**Action** filter](#the-filters) agrees.
- **Each changed value** is a line, its label at the left: the old value, an arrow, then the new one. A value added or
  removed shows alone. In a text, `diffText` marks only the words that changed, or shows both texts whole when almost
  all of it was rewritten; it compares at most about 250 changed words with 250. In a list of entities, `diffEntities`
  marks those added, removed or whose associated value changed, and only says “(new order)” when they moved. A web
  address shows whole, after its text, and is never a link. A date shows whole too, in words. A gallery only counts its
  images (`GalleryChange`): “2 images added, 1 removed”. The links to other items compare like a list of entities, by
  the titles they had.
- **An added item or entity** also shows the values it starts with. A deleted one shows none.
- **Muted lines** give the rest: the IP address, “Header changed”, “Sort title changed” or “Validation rules changed”,
  the number of items deleted with a type, the numbers of items and entities changed by a merge, or what a property that
  [links to entities](item-types.md#properties-that-link-to-entities) or [to
  items](item-types.md#properties-that-link-to-items), or that has [rules](item-types.md#rules), was, once added or
  deleted. A number or a date whose [default filter](item-types.md#default-filter) is **Between** says so then too, and
  so does a [sortable](item-types.md#sortable) property, or a property that is [filterable](item-types.md#filterable),
  or not, unlike others of its kind. A property that is no longer shared names the types that kept it. A change made by
  an AI assistant says “Through Claude”.

## The history of an item or an entity

The **History** button of an item's card and of an entity's row opens the changes of that item or entity alone, from its
own entries. `HistoryDialog` (`resources/js/components/activity-log/history-dialog.tsx`) shows them like the page does,
with another heading, since its title already names the item: **Edited**, **Added** or, for an entity, “Merged with
Tolkien, J. R. R.” It fetches them when it opens, without a visit, so the list behind keeps its page and its filters.

| Route | Handler | For |
| --- | --- | --- |
| `GET /items/{item}/history` | `item_histories::show` | Its owner. For anyone else, administrators included, it answers `404`, as if the item didn't exist (`ItemPolicy::view_history`) |
| `GET /entities/{entity}/history` | `entity_histories::show` | Every signed-in user |

Both answer the JSON of `History` (`src/models/activity.rs`): `entries`, up to 30 changes, newest first, and `next`, the
`?cursor=` of the older ones, `null` when there are none, which **Show more** sends.

Their readers may not view the log, so an entry holds only what the dialog shows:

- its `id`, `event`, `subject_type`, `changes` and `created_at`;
- of its `properties`, only `labels`, `entities`, `link_values`, `dates`, `image`, `galleries`, `links`, `items`,
  `merged` and `assistant` (`HISTORY_PROPERTIES`), so not how many items a merge changed in everyone's collections. A
  property that the dialog must show has to be added there; one that identifies someone never is;
- its `author` (`causer_type`, `causer_id` and the user's `name`), only for an entity, and only when the reader has the
  `view activity log` permission. Otherwise the key itself is missing. An item's history never has it, since only its
  owner changes it.

What a type does to its items or entities isn't in their entries, so it isn't in their history: a deleted property, for
example.

## Recording something new

- **A model's changes:** implement `ActivityModel` next to the model. Start its options from its log's
  (`LogName::….options()`, which keeps only the columns that changed), and select only safe columns with `log_only`.
  Fill `properties.name` in `before_activity_logged`, or whatever names the subject once it's gone. Then register the
  model with `spatie_activitylog::observe` in `src/app.rs`. When the entry needs a relation, load it before the write; a
  created model comes back without its relations, so create it in `spatie_activitylog::without_logging`, load them, and
  record its `created` entry with `activity_log::record_event`, as `actions::entities::create` does. The same function
  takes properties that the model can't give, like what happened to an image: write in `without_logging`, then record,
  as `actions::items` and `actions::entities` do.
- **Anything else:** record an `actions::activity_log::Entry` with its log and event, and optionally its author
  (`by`), its subject (`about`, or `about_key` without loading it), its changes (`changes`) and its properties
  (`with`). A write that can't load its model, like turning Google off when no key decrypts the secret, records, with
  `changes`, the entry the model would have written. Without an author, it's the request's or the command's.
  `activity_log::as_user` and `as_author` attribute everything a piece of code records, model events included: a new
  console command or scheduled task that writes runs its writes in `as_author(Author::Console, …)`.

In both cases, add the log to `LogName` if it's new, and add the sentence and its translations to
[the page](#how-an-entry-is-shown). A new event also needs its icon, and its action in
`tests/fixtures/activity-actions.json`; when it isn't `other`, in `eventActions` (`action.ts`) and `ActivityAction` too.
For the **Type** filter, an entry about an item, an entity or a property keeps the `item_type_id` or `entity_type_id` of
its type in its properties, and one about a type has it as its subject. An entry written in a transaction is rolled back
with it.

## Retention

A [scheduled task](help/en/server-reference.md#processes) runs `actions::activity_log::prune` daily at midnight UTC: it
deletes the entries older than 365 days, the package's `clean_after_days` default, except those about an item or an
entity that still exists: its [history](#the-history-of-an-item-or-an-entity) lasts as long as it does. Once it's
deleted, alone or with its type, its entries follow the same retention as the others.

The package's `activitylog:clean --force` command doesn't make that exception: it deletes every entry older than 365
days, or than `--days=30`, histories included. A log's name limits it to that log, like
`activitylog:clean security --force` (see the [server reference](help/en/server-reference.md#commands)).
