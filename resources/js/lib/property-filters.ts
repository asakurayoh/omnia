import type { AppliedFilter, AppliedFilters, NumberFilter, Presence, Property, PropertyKind, SortOrder } from '@/types';

/**
 * The filters of a list, one per filterable property: what their fields hold, and what the address says of them. The
 * server reads the address the same way, in `src/models/filters.rs`.
 */

/** Both ways to filter a number keep what was typed, whichever shows. */
export type RangeDraft = { mode: NumberFilter; exactly: string; from: string; to: string };

/** The dates of a period, as they're stored: either can be empty. */
export type PeriodDraft = { from: string; to: string };

/** A filter on whether there is a value, whatever the kind. */
export type PresenceDraft = { is: Presence };

/**
 * What the field of a filter holds: a range for a number, a period for a date; otherwise a text, `yes` or `no`, or an id,
 * empty without one. Any of them can look for an empty or a filled value instead.
 */
export type FilterDraft = string | RangeDraft | PeriodDraft | PresenceDraft;

/** A way to filter a property: by its value, or by whether it has one. */
export type FilterMode = 'contains' | 'is' | NumberFilter | Presence;

/** By property id. */
export type FilterDrafts = Record<string, FilterDraft>;

/** The most characters of a text to look for, as `SEARCH_LENGTH` on the server. */
export const maxSearchLength = 255;

/** Whether a property of this kind has a filter until its administrator says otherwise, as on the server. */
export function filterableByDefault(kind: PropertyKind): boolean {
    return canBeFilterable(kind) && kind !== 'long_text' && kind !== 'url' && kind !== 'gallery';
}

/** Whether the lists can have a filter for a property of this kind at all, as on the server. */
export function canBeFilterable(kind: PropertyKind): boolean {
    return kind !== 'item';
}

/** Whether the lists have a filter for a property. */
export function isFilterable({ kind, filterable }: Pick<Property, 'kind' | 'filterable'>): boolean {
    return canBeFilterable(kind) && (filterable ?? filterableByDefault(kind));
}

/** Whether the lists can be sorted by a property once its administrator says so, as on the server. */
export function canBeSortable({ kind, multiple }: Pick<Property, 'kind' | 'multiple'>): boolean {
    const never: PropertyKind[] = ['long_text', 'url', 'gallery', 'item'];

    return !never.includes(kind) && !(kind === 'entity' && multiple);
}

/** Whether the lists can be sorted by it. */
export function isSortable(property: Pick<Property, 'kind' | 'multiple' | 'sortable'>): boolean {
    return canBeSortable(property) && (property.sortable ?? false);
}

function draftOf(property: Property, applied: AppliedFilter | undefined): FilterDraft {
    if (typeof applied === 'object' && 'is' in applied) return { is: applied.is };
    if (property.kind === 'date') return { from: '', to: '', ...(typeof applied === 'object' && applied) };
    if (property.kind !== 'number') return typeof applied === 'string' ? applied : '';
    const empty = { exactly: '', from: '', to: '' };
    if (applied === undefined) return { ...empty, mode: property.default_filter ?? 'exactly' };

    return typeof applied === 'string'
        ? { ...empty, mode: 'exactly', exactly: applied }
        : { ...empty, mode: 'between', ...applied };
}

/** What the fields hold for the filters of the address; without one, a number starts as its property says. */
export function draftsOf(properties: Property[], applied: AppliedFilters): FilterDrafts {
    return Object.fromEntries(properties.map((property) => [property.id, draftOf(property, applied[property.slug])]));
}

/** The whole number of a field, or nothing while it isn't one. */
function numberOf(text: string): string | undefined {
    const number = Number(text);

    return text.trim() && Number.isSafeInteger(number) ? String(number) : undefined;
}

/** Whether a field holds a number that filters nothing, since it isn't whole or is too large. */
export function isRefusedNumber(text: string): boolean {
    return text.trim() !== '' && numberOf(text) === undefined;
}

function appliedOf(draft: FilterDraft): AppliedFilter | undefined {
    if (typeof draft === 'string') return draft.trim() || undefined;
    if ('is' in draft) return { is: draft.is };
    if (!('mode' in draft)) return endsOf(draft.from || undefined, draft.to || undefined);
    if (draft.mode === 'exactly') return numberOf(draft.exactly);

    return endsOf(numberOf(draft.from), numberOf(draft.to));
}

/** The limits of a range, without the one that is missing. */
function endsOf(from: string | undefined, to: string | undefined): AppliedFilter | undefined {
    if (from === undefined && to === undefined) return undefined;

    return { ...(from !== undefined && { from }), ...(to !== undefined && { to }) };
}

/** The filters of the address for what the fields hold, by slug, in the order of the properties. */
export function filtersOf(properties: Property[], drafts: FilterDrafts): AppliedFilters {
    const filters: AppliedFilters = {};
    for (const { id, slug } of properties) {
        const applied = appliedOf(drafts[id] ?? '');
        if (applied !== undefined) filters[slug] = applied;
    }

    return filters;
}

/** Another way to filter a number, which starts from the one before: from 2018, once it was exactly 2018. */
export function withMode(draft: RangeDraft, mode: NumberFilter): RangeDraft {
    if (mode === draft.mode) return draft;

    return mode === 'between'
        ? { mode, exactly: '', from: draft.exactly, to: '' }
        : { mode, exactly: draft.from || draft.to, from: '', to: '' };
}

/** The ways to filter a property of this kind, in the small select beside its label. A new kind decides its own. */
export function modesOf(kind: PropertyKind): FilterMode[] {
    const byValue: Record<PropertyKind, FilterMode[]> = {
        text: ['contains'],
        long_text: ['contains'],
        number: ['exactly', 'between'],
        date: ['between'],
        entity: ['is'],
        // Their choices are all in the select of the filter itself.
        boolean: [],
        url: [],
        gallery: [],
        // It has no filter.
        item: [],
    };

    return byValue[kind].length > 0 ? [...byValue[kind], 'empty', 'filled'] : [];
}

/** The way a field filters, for what it holds. */
export function modeOf(kind: PropertyKind, draft: FilterDraft): FilterMode {
    if (typeof draft === 'string') return kind === 'entity' ? 'is' : 'contains';
    if ('is' in draft) return draft.is;

    return 'mode' in draft ? draft.mode : 'between';
}

/** What a field holds once it filters another way: it starts over after **Empty** or **Filled**. */
export function draftIn(property: Property, draft: FilterDraft, mode: FilterMode): FilterDraft {
    if (mode === 'empty' || mode === 'filled') return { is: mode };
    const byValue = typeof draft === 'object' && 'is' in draft ? draftOf(property, undefined) : draft;
    const isRange = typeof byValue === 'object' && 'mode' in byValue;

    return isRange && (mode === 'exactly' || mode === 'between') ? withMode(byValue, mode) : byValue;
}

/**
 * Where an entity of `property` leads from the list of an item type, or from that of every item without `type`: to the
 * first page of the same list, in the same order, limited to that entity alone. The list of a type needs a filter for
 * the property, and that of every item a shared one; otherwise the entity leads nowhere.
 */
export function entityListHref(
    type: { slug: string } | undefined,
    property: Property,
    entity: string,
    { by, direction }: SortOrder,
): string | undefined {
    if (type ? !isFilterable(property) : !property.shared_property_id) return undefined;
    const query = new URLSearchParams({
        [type ? `filters[${property.slug}]` : 'entity']: entity,
        sort: by,
        direction,
    });

    return `${type ? `/collection/${type.slug}` : '/'}?${query}`;
}
