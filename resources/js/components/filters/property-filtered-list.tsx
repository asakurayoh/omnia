import type { ReactNode } from 'react';

import { FilteredList } from '@/components/filters/filtered-list';
import { PropertyFilterFields } from '@/components/filters/property-filter-fields';
import { ViewField } from '@/components/filters/view-field';
import { countText, noMatchTitle } from '@/components/items/item-title';
import { Separator } from '@/components/ui/separator';
import { EntityLinksContext, type EntityLinks } from '@/hooks/use-entity-links';
import { usePropertyFilters } from '@/hooks/use-property-filters';
import { showDate } from '@/lib/dates';
import { type Translate, useTranslation } from '@/lib/i18n';
import { isFilterable } from '@/lib/property-filters';
import type { SortedList } from '@/lib/sort-order';
import type { AppliedFilter, AppliedFilters, ListSort, ListViews, Property, TypeName } from '@/types';

/**
 * What the chip of a filter says of it: “2018”, “from 2000”, “March 1965”, “March 1965 – 1990”, “Yes”, “Frank Herbert” or
 * “empty”.
 */
function wantedText(
    { kind, entity_type_id: entityType }: Property,
    wanted: AppliedFilter,
    t: Translate,
    nameOf: NameOf,
) {
    if (typeof wanted !== 'string') {
        if ('is' in wanted) return t(kind === 'boolean' ? 'filters.chip_not_set' : `filters.chip_${wanted.is}`);
        const { from, to } = wanted;
        if (kind === 'date') {
            const [first, last] = [from, to].map((date) => date && showDate(date, t.locale));
            if (!first) return t('filters.chip_to_date', { date: last ?? '' });

            return last
                ? t('filters.chip_between', { from: first, to: last })
                : t('filters.chip_from_date', { date: first });
        }
        if (from === undefined) return t('filters.chip_to', { to: to ?? '' });

        return to === undefined ? t('filters.chip_from', { from }) : t('filters.chip_between', { from, to });
    }
    if (kind === 'date') return showDate(wanted, t.locale);
    if (kind === 'boolean') return t(wanted === 'yes' ? 'common.yes' : 'common.no');

    return kind === 'entity' ? nameOf(wanted, entityType) : wanted;
}

type NameOf = EntityLinks['nameOf'];

type Props = {
    /** The type of the list, unless it mixes several, which don't have the same properties. */
    type: (TypeName & { properties: Property[] }) | undefined;
    list: SortedList;
    links: EntityLinks;
    applied: AppliedFilters;
    sort: ListSort;
    views: ListViews;
    /** What else the address holds, which a filter or another order keeps. */
    address?: Record<string, string>;
    /** How many match, on every page. */
    total: number;
    heading: ReactNode;
    /** What goes at the top of the column, above the order. */
    aside?: ReactNode;
    /** What goes at the end of the row of the filters and the order, below `lg`. */
    rowEnd?: ReactNode;
    children: ReactNode;
};

/**
 * A list of items or entities with its order, a filter for each filterable property of their type, and the views that
 * keep these filters.
 */
export function PropertyFilteredList({
    type,
    links,
    applied,
    total,
    heading,
    aside,
    rowEnd,
    children,
    ...address
}: Props) {
    const t = useTranslation();
    const filters = usePropertyFilters((type?.properties ?? []).filter(isFilterable), { applied, ...address });
    const hasFilters = filters.properties.length > 0;
    const active = filters.properties.flatMap((property) => {
        const wanted = applied[property.slug];
        if (wanted === undefined) return [];
        const value = wantedText(property, wanted, t, links.nameOf);

        return [
            {
                key: property.id,
                label: t('filters.chip', { name: property.label, value }),
                onRemove: () => filters.remove(property),
            },
        ];
    });

    return (
        <EntityLinksContext value={links}>
            <FilteredList
                heading={heading}
                aside={aside}
                rowEnd={rowEnd}
                sorting={{ sort: filters.sort, onChange: filters.sortBy }}
                fields={
                    type &&
                    hasFilters && (
                        <div className="flex flex-col gap-5">
                            <ViewField
                                type={type}
                                list={address.list}
                                views={filters.views}
                                applied={applied}
                                labels={active.map(({ label }) => label)}
                                onChoose={filters.choose}
                            />
                            <Separator />
                            <PropertyFilterFields filters={filters} />
                        </div>
                    )
                }
                active={active}
                clearable={filters.views.chosen !== null}
                onClear={filters.clear}
                results={type && hasFilters ? countText(type, total, t) : undefined}
                noMatch={type && total === 0 ? noMatchTitle(type, t) : null}
            >
                {children}
            </FilteredList>
        </EntityLinksContext>
    );
}
