import { useId } from 'react';

import { FilterField } from '@/components/filters/filter-field';
import { FilterSelect } from '@/components/filters/filter-select';
import { PeriodFields } from '@/components/filters/period-fields';
import { RangeFields } from '@/components/filters/range-fields';
import { EntityCombobox } from '@/components/items/entity-combobox';
import { FieldError, FieldGroup } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import type { PropertyFilters } from '@/hooks/use-property-filters';
import { useTranslation } from '@/lib/i18n';
import { draftIn, type FilterDraft, isRefusedNumber, maxSearchLength, modeOf, modesOf } from '@/lib/property-filters';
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

type Props = {
    property: Property;
    draft: FilterDraft;
    onChange: (draft: FilterDraft, typing?: boolean) => void;
};

function PropertyFilter({ property, draft, onChange }: Props) {
    const t = useTranslation();
    const id = useId();
    const { kind, label } = property;
    if (kind === 'boolean' || kind === 'url' || kind === 'gallery') {
        return <ChoiceFilter property={property} draft={draft} onChange={onChange} />;
    }

    const isInvalid =
        kind === 'number' &&
        typeof draft === 'object' &&
        'mode' in draft &&
        (draft.mode === 'exactly' ? [draft.exactly] : [draft.from, draft.to]).some(isRefusedNumber);

    return (
        <FilterField
            id={id}
            label={label}
            modes={modesOf(kind)}
            mode={modeOf(kind, draft)}
            onModeChange={(mode) => onChange(draftIn(property, draft, mode))}
            invalid={isInvalid}
        >
            <ValueFields id={id} property={property} draft={draft} onChange={onChange} />
            {isInvalid && <FieldError>{t('errors.whole_number')}</FieldError>}
        </FilterField>
    );
}

/** What the property must hold, or a field that says it can be anything, or nothing. */
function ValueFields({
    id,
    property: { kind, label, entity_type_id: entityType, rules },
    draft,
    onChange,
}: Props & { id: string }) {
    const t = useTranslation();
    if (typeof draft === 'object') {
        if ('is' in draft) {
            return (
                <Input
                    id={id}
                    value={t(draft.is === 'empty' ? 'filters.no_value' : 'filters.any_value')}
                    disabled
                    className="bg-muted text-muted-foreground border-transparent shadow-none disabled:opacity-100"
                />
            );
        }

        return kind === 'date' ? (
            <PeriodFields id={id} label={label} value={draft} onChange={onChange} precision={rules?.precision} />
        ) : (
            <RangeFields id={id} label={label} value={draft} onChange={onChange} />
        );
    }

    return kind === 'entity' ? (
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
            maxLength={maxSearchLength}
            autoComplete="off"
        />
    );
}

/** A yes/no, or a link or a gallery, whose filter only says whether it has one: all their choices are in one select. */
function ChoiceFilter({ property: { kind, label }, draft, onChange }: Props) {
    const t = useTranslation();
    const choices =
        kind === 'boolean'
            ? [
                  { value: 'yes', label: t('common.yes') },
                  { value: 'no', label: t('common.no') },
                  { value: 'empty', label: t('items.not_set') },
              ]
            : [
                  { value: 'empty', label: t('filters.empty') },
                  { value: 'filled', label: t('filters.filled') },
              ];

    return (
        <FilterSelect
            label={label}
            allLabel={t('filters.all')}
            value={typeof draft === 'object' && 'is' in draft ? draft.is : typeof draft === 'string' ? draft : ''}
            choices={choices}
            onChange={(chosen) => onChange(chosen === 'empty' || chosen === 'filled' ? { is: chosen } : chosen)}
        />
    );
}
