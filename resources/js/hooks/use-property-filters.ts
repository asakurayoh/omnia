import { useEffect, useState } from 'react';

import { useFilterDrafts } from '@/hooks/use-filter-drafts';
import { sameFilters } from '@/lib/filter-drafts';
import { draftsOf, type FilterDraft, type FilterDrafts, filtersOf } from '@/lib/property-filters';
import { rememberOrder, type SortedList } from '@/lib/sort-order';
import type { AppliedFilters, ListSort, ListViews, Property, SavedView, SortOrder } from '@/types';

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
    /** The user's views of the list, with the one that shows. */
    views: ListViews;
    choose: (view: SavedView) => void;
};

type List = {
    list: SortedList;
    /** The filters of the address. */
    applied: AppliedFilters;
    sort: ListSort;
    views: ListViews;
    /** What else the address holds, which stays there. */
    address?: Record<string, string>;
};

/**
 * What the fields of the properties' filters hold, the order of the list, the view chosen, and what changes them. A
 * visit for the filters or the order always asks for both; only a change of the order keeps the view.
 */
export function usePropertyFilters(
    properties: Property[],
    { list, applied, sort, views, address }: List,
): PropertyFilters {
    const { by, direction, choices } = sort;
    // Another choice shows at once, before its page is there.
    const [order, setOrder] = useState<SortOrder>({ by, direction });
    useEffect(() => setOrder({ by, direction }), [by, direction]);
    const [chosen, setChosen] = useState(views.chosen);
    // After every answer of the server, which may refuse the view that was just chosen.
    useEffect(() => setChosen(views.chosen), [views]);
    const queryOf = (filters: AppliedFilters, order: SortOrder, view: string | null = null) => ({
        ...address,
        filters,
        sort: order.by,
        direction: order.direction,
        ...(view && { view }),
    });
    const { drafts, apply, refresh, replace } = useFilterDrafts<FilterDrafts, AppliedFilters>(
        applied,
        {
            draftsOf: (applied) => draftsOf(properties, applied),
            filtersOf: (drafts) => filtersOf(properties, drafts),
        },
        (filters) => queryOf(filters, order),
    );

    const changeTo = (changed: FilterDrafts, typing?: boolean) => {
        if (!sameFilters(filtersOf(properties, changed), filtersOf(properties, drafts))) setChosen(null);
        apply(changed, typing);
    };
    const show = (filters: AppliedFilters, view: string | null) => {
        setChosen(view);
        replace(filters, queryOf(filters, order, view));
    };

    return {
        properties,
        applied,
        drafts,
        change: (property, draft, typing) => changeTo({ ...drafts, [property.id]: draft }, typing),
        remove: (property) => changeTo({ ...drafts, ...draftsOf([property], {}) }),
        clear: () => show({}, null),
        // A list without its choice any more can still show an order that it had.
        sort: { ...(choices.some((choice) => choice.by === order.by) ? order : { by, direction }), choices },
        sortBy: (order) => {
            setOrder(order);
            rememberOrder(list, order);
            refresh((filters) => queryOf(filters, order, chosen));
        },
        views: { ...views, chosen },
        choose: (view) => show(view.filters, view.id),
    };
}
