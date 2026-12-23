import type { AppliedFilter, AppliedFilters, NumberFilter, Property, PropertyKind } from '@/types';

/**
 * The filters of a list, one per filterable property: what their fields hold, and what the address says of them. The
 * server reads the address the same way, in `src/models/filters.rs`.
 */

/** Both ways to filter a number keep what was typed, whichever shows. */
export type RangeDraft = { mode: NumberFilter; exactly: string; from: string; to: string };

/** What the field of a filter holds: a range for a number; otherwise a text, `yes` or `no`, or an id, empty without one. */
export type FilterDraft = string | RangeDraft;

/** By property id. */
export type FilterDrafts = Record<string, FilterDraft>;

/** The most characters of a text to look for, as `SEARCH_LENGTH` on the server. */
export const maxSearchLength = 255;

/** Whether a property of this kind has a filter until its administrator says otherwise, as on the server. */
export function filterableByDefault(kind: PropertyKind): boolean {
    return kind !== 'long_text' && kind !== 'url';
}

/** Whether the lists have a filter for a property, which a web address never has. */
export function isFilterable({ kind, filterable }: Pick<Property, 'kind' | 'filterable'>): boolean {
    return kind !== 'url' && (filterable ?? filterableByDefault(kind));
}

function draftOf(property: Property, applied: AppliedFilter | undefined): FilterDraft {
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
    if (draft.mode === 'exactly') return numberOf(draft.exactly);
    const [from, to] = [numberOf(draft.from), numberOf(draft.to)];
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

export function sameFilters(some: AppliedFilters, others: AppliedFilters): boolean {
    return JSON.stringify(some) === JSON.stringify(others);
}

/**
 * What the fields hold once the list has these filters: the same `drafts` when they already say so, with what was typed,
 * like a space at the end; otherwise those of the address.
 */
export function draftsFor(properties: Property[], applied: AppliedFilters, drafts: FilterDrafts): FilterDrafts {
    return sameFilters(filtersOf(properties, drafts), applied) ? drafts : draftsOf(properties, applied);
}
