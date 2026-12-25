import { useId } from 'react';

import { DateFilter } from '@/components/filters/date-filter';
import { FilterSelect } from '@/components/filters/filter-select';
import { RangeFilter } from '@/components/filters/range-filter';
import { EntityCombobox } from '@/components/items/entity-combobox';
import { Field, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import type { PropertyFilters } from '@/hooks/use-property-filters';
import { useTranslation } from '@/lib/i18n';
import { type FilterDraft, maxSearchLength } from '@/lib/property-filters';
import type { Property } from '@/types';

/** The fields of the filters of a list, one per property, in their order. */
export function PropertyFilterFields({ filters }: { filters: PropertyFilters }) {
    return (
        <FieldGroup>
            {filters.properties.map((property) => (
                <PropertyFilter
                    key={property.id}
                    property={property}
                    draft={filters.drafts[property.id] ?? ''}
                    onChange={(draft, typing) => filters.change(property, draft, typing)}
                />
            ))}
        </FieldGroup>
    );
}

function PropertyFilter({
    property: { kind, label, entity_type_id: entityType, rules },
    draft,
    onChange,
}: {
    property: Property;
    draft: FilterDraft;
    onChange: (draft: FilterDraft, typing?: boolean) => void;
}) {
    const t = useTranslation();
    const id = useId();
    if (typeof draft !== 'string') {
        return 'mode' in draft ? (
            <RangeFilter label={label} value={draft} onChange={onChange} />
        ) : (
            <DateFilter label={label} value={draft} onChange={onChange} precision={rules?.precision} />
        );
    }

    if (kind === 'boolean') {
        return (
            <FilterSelect
                label={label}
                allLabel={t('filters.all')}
                value={draft}
                choices={[
                    { value: 'yes', label: t('common.yes') },
                    { value: 'no', label: t('common.no') },
                ]}
                onChange={onChange}
            />
        );
    }

    return (
        <Field>
            <FieldLabel htmlFor={id} className="wrap-anywhere">
                {label}
            </FieldLabel>
            {kind === 'entity' ? (
                <EntityCombobox
                    entityType={entityType}
                    id={id}
                    value={draft || null}
                    onChange={(entity) => onChange(entity ?? '')}
                    invalid={false}
                    use="filter"
                />
            ) : (
                <Input
                    id={id}
                    value={draft}
                    onChange={(event) => onChange(event.target.value, true)}
                    placeholder={t('filters.contains')}
                    maxLength={maxSearchLength}
                    autoComplete="off"
                />
            )}
        </Field>
    );
}
