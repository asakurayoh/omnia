import { DateField } from '@/components/dates/date-field';
import { PeriodRows } from '@/components/filters/period-rows';
import { useTranslation } from '@/lib/i18n';
import type { PeriodDraft } from '@/lib/property-filters';
import type { DatePrecision } from '@/types';

/** The fields of a filter on a date: a period, from one date to another, either of which can be empty. */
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
    value: PeriodDraft;
    onChange: (value: PeriodDraft) => void;
    /** The only precision of the property, if it has one. */
    precision?: DatePrecision | null;
}) {
    const t = useTranslation();
    const field = (end: 'from' | 'to') => (
        <DateField
            id={end === 'from' ? id : `${id}-to`}
            label={t(`filters.${end}_of`, { name: label })}
            value={value[end]}
            onChange={(date) => onChange({ ...value, [end]: date })}
            precision={precision}
            align="end"
        />
    );

    return <PeriodRows from={field('from')} to={field('to')} />;
}
