import { PeriodRows } from '@/components/filters/period-rows';
import { Input } from '@/components/ui/input';
import { type TranslationKey, useTranslation } from '@/lib/i18n';
import { isRefusedNumber, type RangeDraft } from '@/lib/property-filters';
import type { NumberFilter } from '@/types';

export const numberFilters: { mode: NumberFilter; hint: TranslationKey }[] = [
    { mode: 'exactly', hint: 'filters.exactly_hint' },
    { mode: 'between', hint: 'filters.between_hint' },
];

/** The fields of a filter on a number or on a day: exactly one, or between two, either of which can be empty. */
export function RangeFields({
    id,
    type = 'number',
    label,
    value,
    onChange,
}: {
    id: string;
    type?: 'number' | 'date';
    label: string;
    value: RangeDraft;
    onChange: (value: RangeDraft, typing: true) => void;
}) {
    const t = useTranslation();
    const isDate = type === 'date';
    const input = (name: 'exactly' | 'from' | 'to') => ({
        type,
        ...(isDate ? { className: 'block dark:scheme-dark' } : { step: 1 }),
        value: value[name],
        'aria-invalid': !isDate && isRefusedNumber(value[name]),
        onChange: (event: { target: { value: string } }) => onChange({ ...value, [name]: event.target.value }, true),
    });

    if (value.mode === 'exactly') return <Input id={id} {...input('exactly')} />;

    return isDate ? (
        <PeriodRows
            from={
                <Input
                    id={id}
                    {...input('from')}
                    max={value.to || undefined}
                    aria-label={t('filters.from_of', { name: label })}
                />
            }
            to={
                <Input
                    {...input('to')}
                    min={value.from || undefined}
                    aria-label={t('filters.to_of', { name: label })}
                />
            }
        />
    ) : (
        <div className="flex items-center gap-2">
            <Input
                id={id}
                {...input('from')}
                aria-label={t('filters.from_of', { name: label })}
                placeholder={t('filters.from')}
            />
            <span aria-hidden="true" className="text-muted-foreground">
                –
            </span>
            <Input {...input('to')} aria-label={t('filters.to_of', { name: label })} placeholder={t('filters.to')} />
        </div>
    );
}
