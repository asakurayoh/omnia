import { useEffect, useState } from 'react';

import { useFilterDrafts } from '@/hooks/use-filter-drafts';
import { draftsOf, type FilterDraft, type FilterDrafts, filtersOf } from '@/lib/property-filters';
import { rememberOrder, type SortedList } from '@/lib/sort-order';
import type { AppliedFilters, ListSort, Property, SortOrder } from '@/types';

export type PropertyFilters = {
    /** The properties that have a filter, in their order. */
    properties: Property[];
    /** Those of the address, which the list matches. */
    applied: AppliedFilters;
    drafts: FilterDrafts;
    change: (property: Property, draft: FilterDraft, typing?: boolean) => void;
    remove: (property: Property) => void;
    clear: () => void;
    /** The order that shows, and what changes it, for this visit and the next ones. */
    sort: ListSort;
    sortBy: (order: SortOrder) => void;
};

type List = {
    list: SortedList;
    /** The filters of the address. */
    applied: AppliedFilters;
    sort: ListSort;
    /** What else the address holds, which stays there. */
    address?: Record<string, string>;
};

/**
 * What the fields of the properties' filters hold, the order of the list, and what changes them: a visit for one always
 * asks for both.
 */
export function usePropertyFilters(properties: Property[], { list, applied, sort, address }: List): PropertyFilters {
    const { by, direction, choices } = sort;
    // Another choice shows at once, before its page is there.
    const [order, setOrder] = useState<SortOrder>({ by, direction });
    useEffect(() => setOrder({ by, direction }), [by, direction]);
    const queryOf = (filters: AppliedFilters, order: SortOrder) => ({
        ...address,
        filters,
        sort: order.by,
        direction: order.direction,
    });
    const { drafts, apply, refresh } = useFilterDrafts<FilterDrafts, AppliedFilters>(
        applied,
        {
            draftsOf: (applied) => draftsOf(properties, applied),
            filtersOf: (drafts) => filtersOf(properties, drafts),
        },
        (filters) => queryOf(filters, order),
    );

    return {
        properties,
        applied,
        drafts,
        change: (property, draft, typing) => apply({ ...drafts, [property.id]: draft }, typing),
        remove: (property) => apply({ ...drafts, ...draftsOf([property], {}) }),
        clear: () => apply(draftsOf(properties, {})),
        // A list without its choice any more can still show an order that it had.
        sort: { ...(choices.some((choice) => choice.by === order.by) ? order : { by, direction }), choices },
        sortBy: (chosen) => {
            setOrder(chosen);
            rememberOrder(list, chosen);
            refresh((filters) => queryOf(filters, chosen));
        },
    };
}
