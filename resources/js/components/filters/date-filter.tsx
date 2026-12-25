import { useId } from 'react';

import { DateField } from '@/components/dates/date-field';
import { PeriodRows } from '@/components/filters/period-rows';
import { Field, FieldLabel } from '@/components/ui/field';
import { useTranslation } from '@/lib/i18n';
import type { PeriodDraft } from '@/lib/property-filters';
import type { DatePrecision } from '@/types';

/** The filter of a date: a period, from one date to another, either of which can be empty. */
export function DateFilter({
    label,
    value,
    onChange,
    precision,
}: {
    label: string;
    value: PeriodDraft;
    onChange: (value: PeriodDraft) => void;
    /** The only precision of the property, if it has one. */
    precision?: DatePrecision | null;
}) {
    const t = useTranslation();
    const id = useId();
    const field = (end: 'from' | 'to') => (
        <DateField
            id={`${id}-${end}`}
            label={t(`filters.${end}_of`, { name: label })}
            value={value[end]}
            onChange={(date) => onChange({ ...value, [end]: date })}
            precision={precision}
            align="end"
        />
    );

    return (
        <Field>
            <FieldLabel htmlFor={`${id}-from`} className="wrap-anywhere">
                {label}
            </FieldLabel>
            <PeriodRows from={field('from')} to={field('to')} />
        </Field>
    );
}
