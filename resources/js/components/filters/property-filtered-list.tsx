import type { ReactNode } from 'react';

import { FilteredList } from '@/components/filters/filtered-list';
import { PropertyFilterFields } from '@/components/filters/property-filter-fields';
import { countText, noMatchTitle } from '@/components/items/item-title';
import { EntityLinksContext, type EntityLinks } from '@/hooks/use-entity-links';
import { usePropertyFilters } from '@/hooks/use-property-filters';
import { showDate } from '@/lib/dates';
import { type Translate, useTranslation } from '@/lib/i18n';
import { isFilterable } from '@/lib/property-filters';
import type { AppliedFilter, AppliedFilters, Property, TypeName } from '@/types';

/** What the chip of a filter says of it: “2018”, “from 2000”, “March 1965 – 1990”, “Yes” or “Frank Herbert”. */
function wantedText(
    { kind, entity_type_id: entityType }: Property,
    wanted: AppliedFilter,
    t: Translate,
    nameOf: NameOf,
) {
    if (typeof wanted !== 'string') {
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
    if (kind === 'boolean') return t(wanted === 'yes' ? 'common.yes' : 'common.no');

    return kind === 'entity' ? nameOf(wanted, entityType) : wanted;
}

type NameOf = EntityLinks['nameOf'];

type Props = {
    /** The type of the list, unless it mixes several, which don't have the same properties. */
    type: (TypeName & { properties: Property[] }) | undefined;
    links: EntityLinks;
    applied: AppliedFilters;
    /** How many match, on every page. */
    total: number;
    heading: ReactNode;
    children: ReactNode;
};

/** A list of items or entities, with a filter for each filterable property of their type. */
export function PropertyFilteredList({ type, links, heading, children, ...props }: Props) {
    const properties = (type?.properties ?? []).filter(isFilterable);
    if (!type || properties.length === 0) {
        return (
            <div className="flex w-full max-w-prose flex-col gap-6">
                {heading}
                {children}
            </div>
        );
    }

    return (
        <EntityLinksContext value={links}>
            <Filtered {...props} type={type} links={links} properties={properties} heading={heading}>
                {children}
            </Filtered>
        </EntityLinksContext>
    );
}

function Filtered({
    type,
    links,
    properties,
    applied,
    total,
    heading,
    children,
}: Props & { type: TypeName; properties: Property[] }) {
    const t = useTranslation();
    const filters = usePropertyFilters(properties, applied);

    return (
        <FilteredList
            heading={heading}
            fields={<PropertyFilterFields filters={filters} />}
            active={filters.properties.flatMap((property) => {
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
            })}
            onClear={filters.clear}
            results={countText(type, total, t)}
            noMatch={total === 0 ? noMatchTitle(type, t) : null}
        >
            {children}
        </FilteredList>
    );
}
