import { useFilterDrafts } from '@/hooks/use-filter-drafts';
import { draftsOf, type FilterDraft, type FilterDrafts, filtersOf } from '@/lib/property-filters';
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

/** What the fields of the properties' filters hold, and what changes them. */
export function usePropertyFilters(properties: Property[], applied: AppliedFilters): PropertyFilters {
    const { drafts, apply } = useFilterDrafts<FilterDrafts, AppliedFilters>(
        applied,
        {
            draftsOf: (applied) => draftsOf(properties, applied),
            filtersOf: (drafts) => filtersOf(properties, drafts),
        },
        (filters) => ({ filters }),
    );

    return {
        properties,
        applied,
        drafts,
        change: (property, draft, typing) => apply({ ...drafts, [property.id]: draft }, typing),
        remove: (property) => apply({ ...drafts, ...draftsOf([property], {}) }),
        clear: () => apply(draftsOf(properties, {})),
    };
}
