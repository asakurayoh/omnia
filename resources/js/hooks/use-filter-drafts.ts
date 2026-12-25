import { useEffect, useRef, useState } from 'react';

import { useFilterVisit } from '@/hooks/use-filter-visit';
import { draftsFor, type FilterFields, sameFilters } from '@/lib/filter-drafts';

type Query = Parameters<ReturnType<typeof useFilterVisit>>[0];

/**
 * What the fields of a list's filters hold, wherever they show, and the visits that apply them: `applied` are the
 * filters of the address, which the list matches, and `queryOf` writes others for it.
 */
export function useFilterDrafts<Drafts, Applied>(
    applied: Applied,
    fields: FilterFields<Drafts, Applied>,
    queryOf: (filters: Applied) => Query,
): {
    drafts: Drafts;
    apply: (changed: Drafts, typing?: boolean) => void;
    /** Asks for the list again with the same fields, once `queryOf` writes something else beside them. */
    refresh: (queryOf: (filters: Applied) => Query) => void;
    /** Fills the fields with other filters, and always asks for the list, even when only `query` tells it apart. */
    replace: (filters: Applied, query: Query) => void;
} {
    const visit = useFilterVisit();
    const [drafts, setDrafts] = useState(() => fields.draftsOf(applied));
    /** The last filters asked for, until their page is there. */
    const asked = useRef<Applied>(undefined);
    const key = JSON.stringify(applied);

    useEffect(() => {
        // While a page is on its way, the list may be behind what is being typed. Otherwise the filters changed from
        // elsewhere, like after adding an item, which shows the whole list, and the fields follow them.
        if (!asked.current) setDrafts((drafts) => draftsFor(fields, applied, drafts));
        // `key` stands for `applied`.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [key]);

    const ask = (filters: Applied, query: Query, typing?: boolean) => {
        asked.current = filters;
        const onFinish = () => {
            if (asked.current === filters) asked.current = undefined;
        };
        visit(query, { typing, onFinish });
    };

    const apply = (changed: Drafts, typing?: boolean) => {
        setDrafts(changed);
        const filters = fields.filtersOf(changed);
        if (sameFilters(filters, asked.current ?? applied)) return;
        ask(filters, queryOf(filters), typing);
    };

    const refresh = (queryOf: (filters: Applied) => Query) => {
        const filters = fields.filtersOf(drafts);
        ask(filters, queryOf(filters));
    };

    const replace = (filters: Applied, query: Query) => {
        setDrafts(fields.draftsOf(filters));
        ask(filters, query);
    };

    return { drafts, apply, refresh, replace };
}
