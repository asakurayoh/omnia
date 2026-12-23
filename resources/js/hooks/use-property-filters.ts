import { useEffect, useRef, useState } from 'react';

import { useFilterVisit } from '@/hooks/use-filter-visit';
import {
    draftsFor,
    draftsOf,
    type FilterDraft,
    type FilterDrafts,
    filtersOf,
    sameFilters,
} from '@/lib/property-filters';
import type { AppliedFilters, Property } from '@/types';

export type PropertyFilters = {
    /** The properties that have a filter, in their order. */
    properties: Property[];
    /** Those of the address, which the list matches. */
    applied: AppliedFilters;
    drafts: FilterDrafts;
    change: (property: Property, draft: FilterDraft, typing?: boolean) => void;
    remove: (property: Property) => void;
    clear: () => void;
};

/** What the filters' fields hold, wherever they show, and the visits that apply them. */
export function usePropertyFilters(properties: Property[], applied: AppliedFilters): PropertyFilters {
    const visit = useFilterVisit();
    const [drafts, setDrafts] = useState(() => draftsOf(properties, applied));
    /** The last filters asked for, until their page is there. */
    const asked = useRef<AppliedFilters>(undefined);
    const key = JSON.stringify(applied);

    useEffect(() => {
        // While a page is on its way, the list may be behind what is being typed. Otherwise the filters changed from
        // elsewhere, like after adding an item, which shows the whole list, and the fields follow them.
        if (!asked.current) setDrafts((drafts) => draftsFor(properties, applied, drafts));
        // `key` stands for `applied`.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [key]);

    const apply = (changed: FilterDrafts, typing?: boolean) => {
        setDrafts(changed);
        const filters = filtersOf(properties, changed);
        if (sameFilters(filters, asked.current ?? applied)) return;
        asked.current = filters;
        const onFinish = () => {
            if (asked.current === filters) asked.current = undefined;
        };
        visit({ filters }, { typing, onFinish });
    };

    return {
        properties,
        applied,
        drafts,
        change: (property, draft, typing) => apply({ ...drafts, [property.id]: draft }, typing),
        remove: (property) => apply({ ...drafts, ...draftsOf([property], {}) }),
        clear: () => apply(draftsOf(properties, {})),
    };
}
