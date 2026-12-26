import type { DevToolbarChoice } from '@/lib/dev-toolbar';
import type { Locale } from '@/lib/i18n';
import type { IsbnRanges } from '@/lib/isbn';
import type { Theme } from '@/lib/theme';

/** The permission names in `src/models/permissions.rs`. */
export type Permission = 'manage settings' | 'manage item types' | 'manage entity types' | 'view activity log';

export type User = {
    id: number;
    name: string;
    email: string;
    theme: Theme;
    /** What the button of the account menu shows. */
    picture: Picture;
    /** Their own image, kept while they show another picture, with its visible area. */
    image: SavedImage | null;
    image_crop: ImageArea | null;
    /** The address of their Gravatar, which exists even if they have none. */
    gravatar: string;
    permissions: Permission[];
};

/** `icon` is the user icon, the same for everyone. */
export type Picture = 'icon' | 'gravatar' | 'image';

export type DevToolbarUser = Pick<User, 'id' | 'name' | 'email'>;

/**
 * Only in the local environment; `null` elsewhere. `users` lists whom to sign in as, for guests only. `choice` is the
 * session's choice to hide or show the button.
 */
export type DevToolbar = {
    installed: boolean;
    google: boolean;
    /** Where to read the emails sent; `null` when they don’t go to Mailpit. */
    mailpitUrl: string | null;
    loginEmail: string | null;
    /** `null` until the session makes a choice. */
    choice: DevToolbarChoice | null;
    users: DevToolbarUser[];
};

export type SharedProps = {
    locale: Locale;
    auth: { user: User | null };
    status: string | null;
    devToolbar: DevToolbar | null;
    /** The item types, in the administrators' order, for the links to the collection's pages; empty for visitors. */
    collectionMenu: CollectionMenuEntry[];
    /** Whether an entity type exists, which shows the Entities link; `false` for visitors. */
    hasEntityTypes: boolean;
    /** Whether users can connect AI assistants, which shows the Assistants link; `false` for visitors. */
    hasAssistants: boolean;
    /** Where the hyphens of an ISBN go; visitors have none. */
    isbnRanges?: IsbnRanges;
};

/** `count` is how many items of the type the user has. */
export type CollectionMenuEntry = Pick<TypeName, 'plural' | 'slug'> & { count: number };

/** The sections of the help index, from `build.rs`. */
export type HelpSection = 'start' | 'using' | 'administration' | 'installation';

export type Gender = 'masculine' | 'feminine';

export type PropertyKind = 'text' | 'long_text' | 'number' | 'boolean' | 'date' | 'url' | 'entity' | 'gallery' | 'item';

export type Property = {
    id: string;
    label: string;
    slug: string;
    kind: PropertyKind;
    required: boolean;
    /** The type of the entities an `entity` property links to. */
    entity_type_id?: string | null;
    /** Whether an item, or an entity, may link to several entities, or to several items, through it. */
    multiple?: boolean;
    /** The types of the items an `item` property links to, by id. */
    linked_item_types?: LinkedItemTypes | null;
    /** Whether its links show on both items; only when it's shared. */
    two_way?: boolean;
    /** What the other item calls a two-way link; without it, both have the same label. */
    other_label?: string | null;
    /** What it associates with each entity, like the role of each actor; only when it may link to several. */
    link_value?: LinkValue | null;
    /** What its values must respect. */
    rules?: PropertyRules | null;
    /** Whether the lists have a filter for it. */
    filterable?: boolean;
    /** How the filter of a number starts; the other kinds always have `exactly`. */
    default_filter?: NumberFilter;
    /** Whether the lists can be sorted by it. */
    sortable?: boolean;
    /** The shared property it uses, if any: all but `required` is then the same for every item type that uses it. */
    shared_property_id?: string | null;
};

/** Every item type, those added later included, or some. */
export type LinkedItemTypes = 'all' | string[];

/** A property that several item types can use, with what is the same for all of them. */
export type SharedProperty = Omit<Property, 'required' | 'shared_property_id'>;

/** How to filter a number: one value, or from one to another. */
export type NumberFilter = 'exactly' | 'between';

/**
 * A filter of a list, as its address holds it: a text to find, a whole number, `yes` or `no`, the id of an entity, the
 * limits of a number or of a date, or whether there is a value.
 */
export type AppliedFilter = string | { from?: string; to?: string } | { is: Presence };

/** Whether a property has no value, or any. */
export type Presence = 'empty' | 'filled';

/** By the slug of their property, in the order of the properties. */
export type AppliedFilters = Record<string, AppliedFilter>;

export type SortDirection = 'asc' | 'desc';

/** `by` is `title`, `created` or a property, as the address names it. */
export type SortOrder = { by: string; direction: SortDirection };

/** What a list can be sorted by, with the direction it starts with; without a label, one of the fixed choices. */
export type SortChoice = SortOrder & { label: string | null; kind: PropertyKind };

/** The order of a list, and all those it can have. */
export type ListSort = SortOrder & { choices: SortChoice[] };

/** How a list of items shows them: as cards, or as a grid of images. */
export type ListDisplay = 'list' | 'grid';

/** Filters that the user named, those that still make sense, as the address holds them. */
export type SavedView = { id: string; name: string; filters: AppliedFilters };

/** The user's views of a list, in alphabetical order, and the id of the one chosen. */
export type ListViews = { chosen: string | null; choices: SavedView[] };

export type TextFormat = 'isbn' | 'barcode';

/** The last part of a date that is known. */
export type DatePrecision = 'year' | 'month' | 'day';

/** How many items, or entities, have dates of exactly these precisions for a property, the least precise first. */
export type DateUses = { precisions: DatePrecision[]; count: number };

/**
 * Each kind has its own rules: a format or lengths for a text, lengths for a long text, limits for a number, a
 * precision for a date, whose values each choose their own without one, a maximum for a gallery.
 */
export type PropertyRules = {
    format?: TextFormat | null;
    min_length?: number | null;
    max_length?: number | null;
    min?: number | null;
    max?: number | null;
    precision?: DatePrecision | null;
    /** How many images a gallery takes. */
    max_images?: number | null;
};

export type LinkValueKind = Exclude<PropertyKind, 'long_text' | 'url' | 'gallery' | 'item'>;

export type LinkValue = {
    label: string;
    kind: LinkValueKind;
    /** The type of the entities it can be, for the `entity` kind only. */
    entity_type_id: string | null;
    /** Whether each entity must have one. */
    required: boolean;
    /** What each value must respect. */
    rules?: PropertyRules | null;
};

/**
 * One entity that an item or another entity links to, through a property: an object when the property associates a value
 * with each, without `value` when it's empty; a plain id otherwise, or when it was saved before its property associated
 * one.
 */
export type StoredLink = string | { entity: string; value?: ItemValue };

/**
 * A property in a form: `id` is missing until it is saved, and `key` tells the rows apart. `share` makes it a shared
 * property once saved.
 */
export type PropertyDraft = Omit<Property, 'id'> & { id?: string; key: string; share?: boolean };

/** What step 1 of the wizard of an item type or an entity type defines. */
export type TypeName = {
    singular: string;
    plural: string;
    gender: Gender;
    slug: string;
};

/** The whole step: an entity type also says whether its entities can have an image, and have a page. */
export type TypeDefinition = TypeName & { allows_image?: boolean; has_page?: boolean };

/**
 * A property of an entity type, by id, that what links to an entity shows of it, with the text around its value;
 * `secondary` shows it smaller and paler.
 */
export type EntityField = { property: string; prefix: string; suffix: string; secondary: boolean };

/**
 * A property in a zone of a header template, with the text around its value; `secondary` shows it smaller and paler.
 * `fields` are what a property that links to entities shows of each, in place of its title: the display is then each
 * field's, and `secondary` is `false`.
 */
export type HeaderEntry = EntityField & { fields: EntityField[] };

export type HeaderTemplate = { title: HeaderEntry[]; subtitle: HeaderEntry[] };

/**
 * How an item or an entity presents itself: the first template whose properties all have a value. The server stores
 * properties by id and receives them by slug.
 */
export type TypeHeader = { subtitle_position: 'below' | 'above'; templates: HeaderTemplate[] };

/** What the lists of a type are sorted by in the order of titles: lines of properties, or the header's title without. */
export type SortTitle = string[][] | null;

/** What a property has for others to be required. The last two are for a yes/no only. */
export type RuleCondition = 'filled' | 'empty' | 'yes' | 'no';

/** What the properties of a type require of each other. The server stores them by id and receives them by slug. */
export type TypeRule =
    | { rule: 'at_least_one' | 'at_most_one'; properties: string[] }
    /** `properties` have a value once `property` meets the condition. */
    | { rule: 'required_when'; property: string; is: RuleCondition; properties: string[] }
    /** Two numbers: the first isn't above the second. */
    | { rule: 'in_order'; properties: string[] };

/** The areas of an item's card, with their properties: `left` and `right` side by side, then `wide` across the card. */
export type ItemAreas = { left: string[]; right: string[]; wide: string[] };

/**
 * Which properties an item's card shows under its header, and where. A property in no area isn't on the card; `null`
 * places nothing. `fields` are what the card shows of each entity of a property, in place of its title. The server
 * stores properties by id and receives them by slug.
 */
export type ItemLayout = ItemAreas & { fields: Record<string, EntityField[]> };

/** The same for an entity's card, which has a single area: a `list` of its properties, in their order. */
export type EntityLayout = { list: string[]; fields: Record<string, EntityField[]> };

export type ItemType = TypeName & {
    id: string;
    properties: Property[];
    header: TypeHeader;
    sort_title: SortTitle;
    layout: ItemLayout | null;
    validation: TypeRule[] | null;
    /** How many items of every user have this type; only the Item types page sends it. */
    items_count?: number;
};

/**
 * An entity type; without a layout, an entity's card shows nothing under its header.
 */
export type EntityType = TypeName & {
    id: string;
    properties: Property[];
    header: TypeHeader;
    sort_title: SortTitle;
    layout: EntityLayout | null;
    validation: TypeRule[] | null;
    /** Whether its entities can have an image. */
    allows_image: boolean;
    /** Whether each of its entities has a page. */
    has_page: boolean;
    /** How many entities have this type; only the Entity types and Entities pages send it. */
    entities_count?: number;
};

/** A value of an item or an entity: text, a whole number, or yes/no. An empty value is left out. */
export type ItemValue = string | number | boolean;

/** The value of a `url` property: `text` shows in place of the address, and is left out when it's empty. */
export type WebAddress = { url: string; text?: string };

/**
 * An item of the collection; its values are keyed by property id. An `entity` property lists its entities, a `gallery`
 * its images, and an `item` one its items, those of its other side apart: see `lib/item-links.ts`.
 */
export type Item = {
    id: string;
    item_type_id: string;
    values: Record<string, ItemValue | WebAddress | StoredLink[] | SavedImage[]>;
    image: SavedImage | null;
    /** The items that lose a link when it's deleted, by id. */
    linked_by: string[];
    created_at: string;
    updated_at: string;
};

/** An uploaded image, with the size of the original; `lib/images.ts` gives its addresses. */
export type SavedImage = { id: string; width: number; height: number };

/** The part of an image that shows in a frame: the square around it, in pixels of the original. */
export type ImageArea = { x: number; y: number; size: number };

/** An entity, shared by every user; its values are keyed by property id. */
export type Entity = {
    id: string;
    entity_type_id: string;
    values: Record<string, ItemValue | WebAddress | StoredLink[] | SavedImage[]>;
    /** Only when its type allows one. */
    image: SavedImage | null;
    created_at: string;
    updated_at: string;
};

/** What a page gets of an entity that its items or entities link to: its values are only those that they show. */
export type LinkedEntity = { title: string | null } & Pick<Entity, 'values'>;

/** What a page gets of an item that another one links to, with the name of its type. */
export type LinkedItem = { title: string | null; singular: string };

/** One page of a Laravel paginator, as the server sends it. */
export type Paginator<T> = {
    data: T[];
    current_page: number;
    last_page: number;
    total: number;
    prev_page_url: string | null;
    next_page_url: string | null;
};

export type ActivityLogName = 'security' | 'users' | 'settings' | 'item_types' | 'items' | 'entity_types' | 'entities';

/** What an entry did, which gives its icon its color. Every event has exactly one. */
export type ActivityAction = 'added' | 'edited' | 'deleted' | 'other';

/** The filters of the activity log's address, `null` or left out without one. */
export type ActivityFilters = {
    log?: ActivityLogName | null;
    /** The id of an item type or an entity type. */
    type?: string | null;
    action?: ActivityAction | null;
    /** A user's id, or `console`. */
    author?: string | null;
    /** One day, like `2026-12-18`, or else those between `from` and `to`. */
    date?: string | null;
    from?: string | null;
    to?: string | null;
    /** The time zone of these days. */
    tz?: string | null;
};

/** Values before (`old`) and after (`attributes`) a change; the server sends `[]` when there are none. */
export type ActivityChanges = {
    old?: Record<string, unknown>;
    attributes?: Record<string, unknown>;
};

/** What an entry shows under its heading, in the activity log and in a history. */
export type LoggedChange = {
    id: number;
    event: string | null;
    subject_type: string | null;
    changes: ActivityChanges | [];
    properties: Record<string, unknown> | [];
    created_at: string;
};

export type ActivityCauser = {
    /** `user`, or `console`. */
    causer_type: string | null;
    causer_id: string | null;
};

export type ActivityEntry = LoggedChange & ActivityCauser & { log: string | null };

/** A change of an item or an entity, with its author only for those who may view the activity log. */
export type HistoryEntry = LoggedChange & {
    author?: ActivityCauser & {
        /** The user's name, or `null` for a deleted user and for the authors that aren't users. */
        name: string | null;
    };
};

/** How many items are in a range of numbers, years or months (`2026-12`), both ends included. */
export type StatisticsRange = { from: string; to: string; count: number };

/** The items added over a period: a year, `all`, or `null` for the last 12 months. */
export type AddedStatistics = {
    period: string | null;
    /** The time zone of the months; `null` when the address has none, or an unknown one. */
    tz: string | null;
    /** The years to choose from, the current one first. */
    years: number[];
    columns: StatisticsRange[];
};

export type FrequentEntity = { id: string; title: string | null; count: number };

export type FrequentEntities = { entities: FrequentEntity[]; has_more: boolean };

/** What the user's items of a type say about one of its properties. */
export type PropertyChart = { id: string; label: string; entity_type_id: string | null } & (
    | ({ kind: 'entity' } & FrequentEntities)
    | { kind: 'number' | 'date'; ranges: StatisticsRange[] }
    | { kind: 'boolean'; yes: number; no: number; not_set: number }
);
