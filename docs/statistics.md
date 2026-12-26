# Statistics

**Statistics** shows a user what their own [items](items.md) say in numbers: how many there are, when they were added,
which authors come up most. It is something to look at: no bar, name or number is a link. Every signed-in user has it,
from the link after **My collection** in the application's header. Nobody sees another user's.

## Routes

| Action | Route | Handler |
| --- | --- | --- |
| The statistics of every item | `GET /statistics` | `statistics::show` |
| Those of one type, by its slug | `GET /statistics/{item_type}` | `statistics_types::show` |
| The next most frequent entities of a property, in JSON | `GET /statistics/{item_type}/properties/{item_type_property}/entities?offset=5` | `statistics_entities::index` |

Both pages render `Statistics` (`resources/js/pages/Statistics.tsx`, from `statistics::render`) with:

- `itemTypeId`, the id of the page's type, or `null`. An unknown slug answers `404`;
- `added`, the [items added](#items-added) over a period;
- `charts`, the [charts of the type's properties](#charts-of-properties), in their order; empty for every item;
- `itemTypes` and `entityTypes`, with their properties, for the form of a new item.

The numbers of items, in total and by type, come from the shared prop
[`collectionMenu`](authentication.md#shared-props), like those of the tabs, so they always agree.

The third route takes the number of entities already shown, and answers up to 10 `entities`, and `has_more`. A property
that isn't of that type, or doesn't link to entities, is a `404`.

## Items added

Two parameters of the address choose what **Added** shows (`AddedFilters`). A value that makes no sense is ignored:

| Parameter | What |
| --- | --- |
| `period` | A year, from that of the user's first item, of any type, to the current one: a column for each of its months. `all`: a column for each year, or [round ranges](#round-ranges) of years beyond 10. Without it, the last 12 months, the current one included |
| `tz` | The time zone of the months and years, like `America/Toronto`; UTC without it, as in the [activity log](activity-log.md#the-filters) |

- **The items counted** are those that still exist, by `created_at`: a deleted item no longer counts.
- **The time zone** is only known by the browser. A link to the page doesn't have it, so `AddedCard` asks for `added`
  again with it when it opens. The tabs keep both parameters (`statisticsLinks`, in `resources/js/lib/navigation.ts`).
- **Another period** reloads `added` alone: the other props are lazy.

## Charts of properties

A type has a chart for each property that suits one and that at least one of the user's items has a value for:

| Kind | Chart |
| --- | --- |
| `entity` | The 5 entities that the most items use, then 10 more each time. Equal counts are in the order of their [sort titles](items.md#sort-title). An item counts once for each of its entities, even when it links to it several times with different [values](items.md#the-value-of-a-link) |
| `number` | How many items are in each [round range](#round-ranges) |
| `date` | How many items have a date in each round range of years. Only the year counts, since a date of any [precision](item-types.md#precision-of-a-date) has one |
| `boolean` | How many items say yes, no, or nothing |
| `text`, `long_text`, `url`, `gallery`, `item` | None, nor for a value associated with an entity |

Items without a value count only in the **Not set** of a yes/no. No setting chooses the properties. A new property kind
decides whether it has a chart in `Chart::of` (`src/models/statistics.rs`): add its row here and to the help's
[statistics page](help/en/statistics.md#the-statistics-of-a-type), in both languages.

### Round ranges

`round_ranges` chooses the smallest width among 1, 2, 5, 10, 20, 50, 100… that gives at most 10 ranges, each starting at
a multiple of its width: years from 1950 to 2023 go in decades, and ratings from 1 to 5 stay one by one. An empty range
between two others keeps its place, with a 0. The ends of a range are sent as text, since a number can be beyond what
JavaScript counts exactly.

## The queries

Everything is counted in SQL when the page opens, in `src/models/statistics.rs`, without a cache. Each query has the
condition on `user_id`. Both pages are in the [speed measures](items.md#speed).

## The page

The components are in `resources/js/components/statistics/`: `charts.tsx` draws the bars, as the [design
rules](design.md#charts) say, `added-card.tsx` has the select of the period, and `entity-chart.tsx` has the **Show
more** button of a ranking of entities.

From `lg` up, tabs under the header choose the type; below, a select beside the title does (see the [header's
rules](design.md#the-header)). Without any item, there is neither, and the page says **No statistics yet**, with the
button that adds an item: `AddItemButton` and `ItemDialog` (`resources/js/components/items/add-item.tsx`), shared with
**My collection**. A type without items says the same, and keeps the tabs. Adding an item from there leads back to the
statistics. Without any item type, the page says what **My collection** says (`NoItemTypes`).
