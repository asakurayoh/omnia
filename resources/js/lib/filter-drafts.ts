/** How the fields of a list's filters read those of its address, and what they ask for. */
export type FilterFields<Drafts, Applied> = {
    /** What the fields hold for the filters of the address. */
    draftsOf: (applied: Applied) => Drafts;
    /** The filters of the address for what the fields hold, always in the same order. */
    filtersOf: (drafts: Drafts) => Applied;
};

export function sameFilters<Applied>(some: Applied, others: Applied): boolean {
    return JSON.stringify(some) === JSON.stringify(others);
}

/**
 * What the fields hold once the list has these filters: the same `drafts` when they already say so, with what was typed,
 * like a space at the end; otherwise those of the address.
 */
export function draftsFor<Drafts, Applied>(
    { draftsOf, filtersOf }: FilterFields<Drafts, Applied>,
    applied: Applied,
    drafts: Drafts,
): Drafts {
    return sameFilters(filtersOf(drafts), applied) ? drafts : draftsOf(applied);
}
