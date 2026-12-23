import { useId } from 'react';

import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { type TranslationKey, useTranslation } from '@/lib/i18n';
import { isRefusedNumber, type RangeDraft, withMode } from '@/lib/property-filters';
import type { NumberFilter } from '@/types';

export const numberFilters: { mode: NumberFilter; label: TranslationKey; hint: TranslationKey }[] = [
    { mode: 'exactly', label: 'filters.exactly', hint: 'filters.exactly_hint' },
    { mode: 'between', label: 'filters.between', hint: 'filters.between_hint' },
];

/** The filter of a number: exactly one, or between two, either of which can be empty. */
export function RangeFilter({
    label,
    value,
    onChange,
}: {
    label: string;
    value: RangeDraft;
    onChange: (value: RangeDraft, typing?: boolean) => void;
}) {
    const t = useTranslation();
    const id = useId();
    const isInvalid = (value.mode === 'exactly' ? [value.exactly] : [value.from, value.to]).some(isRefusedNumber);
    const input = (name: 'exactly' | 'from' | 'to') => ({
        type: 'number',
        step: 1,
        value: value[name],
        'aria-invalid': isRefusedNumber(value[name]),
        onChange: (event: { target: { value: string } }) => onChange({ ...value, [name]: event.target.value }, true),
    });

    return (
        <Field data-invalid={isInvalid}>
            <div className="flex items-center justify-between gap-2">
                <FieldLabel htmlFor={id} className="min-w-0 wrap-anywhere">
                    {label}
                </FieldLabel>
                <Select<NumberFilter>
                    value={value.mode}
                    items={numberFilters.map(({ mode, label }) => ({ value: mode, label: t(label) }))}
                    onValueChange={(mode) => mode && onChange(withMode(value, mode))}
                >
                    <SelectTrigger
                        size="sm"
                        aria-label={t('filters.mode_of', { name: label })}
                        className="text-muted-foreground hover:text-foreground -my-1.5 -mr-2 shrink-0 border-transparent px-2 shadow-none dark:bg-transparent"
                    >
                        <SelectValue />
                    </SelectTrigger>
                    <SelectContent align="end">
                        {numberFilters.map(({ mode, label }) => (
                            <SelectItem key={mode} value={mode}>
                                {t(label)}
                            </SelectItem>
                        ))}
                    </SelectContent>
                </Select>
            </div>
            {value.mode === 'exactly' ? (
                <Input id={id} {...input('exactly')} />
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
                    <Input
                        {...input('to')}
                        aria-label={t('filters.to_of', { name: label })}
                        placeholder={t('filters.to')}
                    />
                </div>
            )}
            {isInvalid && <FieldError>{t('errors.whole_number')}</FieldError>}
        </Field>
    );
}
