import { DateField } from '@/components/dates/date-field';
import { PeriodRows } from '@/components/filters/period-rows';
import { useTranslation } from '@/lib/i18n';
import type { RangeDraft } from '@/lib/property-filters';
import type { DatePrecision } from '@/types';

/** The fields of a filter on a date: exactly one, or a period, from one to another, either of which can be empty. */
export function PeriodFields({
    id,
    label,
    value,
    onChange,
    precision,
}: {
    /** The id of the first date. */
    id: string;
    label: string;
    value: RangeDraft;
    onChange: (value: RangeDraft) => void;
    /** The only precision of the property, if it has one. */
    precision?: DatePrecision | null;
}) {
    const t = useTranslation();
    const field = (name: 'exactly' | 'from' | 'to') => (
        <DateField
            id={name === 'to' ? `${id}-to` : id}
            label={name === 'exactly' ? label : t(`filters.${name}_of`, { name: label })}
            value={value[name]}
            onChange={(date) => onChange({ ...value, [name]: date })}
            precision={precision}
            align="end"
        />
    );

    return value.mode === 'exactly' ? field('exactly') : <PeriodRows from={field('from')} to={field('to')} />;
}
