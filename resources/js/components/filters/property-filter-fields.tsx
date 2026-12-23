import { useId } from 'react';

import { RangeFilter } from '@/components/filters/range-filter';
import { EntityCombobox } from '@/components/items/entity-combobox';
import { Field, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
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

const ALL = 'all';

function PropertyFilter({
    property: { kind, label, entity_type_id: entityType },
    draft,
    onChange,
}: {
    property: Property;
    draft: FilterDraft;
    onChange: (draft: FilterDraft, typing?: boolean) => void;
}) {
    const t = useTranslation();
    const id = useId();
    if (typeof draft !== 'string') return <RangeFilter label={label} value={draft} onChange={onChange} />;

    const choices = [
        { value: ALL, label: t('filters.all') },
        { value: 'yes', label: t('common.yes') },
        { value: 'no', label: t('common.no') },
    ];

    return (
        <Field>
            <FieldLabel {...(kind === 'boolean' ? { id } : { htmlFor: id })} className="wrap-anywhere">
                {label}
            </FieldLabel>
            {kind === 'boolean' ? (
                <Select<string>
                    value={draft || ALL}
                    items={choices}
                    onValueChange={(chosen) => onChange(chosen && chosen !== ALL ? chosen : '')}
                >
                    <SelectTrigger aria-labelledby={id} className="w-full">
                        <SelectValue />
                    </SelectTrigger>
                    <SelectContent>
                        {choices.map((choice) => (
                            <SelectItem key={choice.value} value={choice.value}>
                                {choice.label}
                            </SelectItem>
                        ))}
                    </SelectContent>
                </Select>
            ) : kind === 'entity' ? (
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
