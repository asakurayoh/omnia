import type { ReactNode } from 'react';

import { Field, FieldLabel } from '@/components/ui/field';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { type TranslationKey, useTranslation } from '@/lib/i18n';
import type { FilterMode } from '@/lib/property-filters';
import { cn } from '@/lib/utils';

export const modeLabels: Record<FilterMode, TranslationKey> = {
    contains: 'filters.contains',
    is: 'filters.is',
    exactly: 'filters.exactly',
    between: 'filters.between',
    empty: 'filters.empty',
    filled: 'filters.filled',
};

/** A filter that works in several ways, which a small select at the right of its label offers. */
export function FilterField<Mode extends FilterMode>({
    id,
    label,
    modes,
    mode,
    onModeChange,
    invalid = false,
    children,
}: {
    /** The id of its field, the first one when it has two. */
    id: string;
    label: string;
    modes: Mode[];
    mode: Mode;
    onModeChange: (mode: Mode) => void;
    invalid?: boolean;
    children: ReactNode;
}) {
    const t = useTranslation();
    const choices = modes.map((value) => ({ value, label: t(modeLabels[value]) }));

    return (
        <Field data-invalid={invalid}>
            <div className="flex items-center justify-between gap-2">
                <FieldLabel htmlFor={id} className="min-w-0 wrap-anywhere">
                    {label}
                </FieldLabel>
                <Select<Mode> value={mode} items={choices} onValueChange={(chosen) => chosen && onModeChange(chosen)}>
                    <SelectTrigger
                        size="sm"
                        aria-label={t('filters.mode_of', { name: label })}
                        className={cn(
                            'text-muted-foreground hover:text-foreground -my-1.5 -mr-2 shrink-0 border-transparent px-2 shadow-none dark:bg-transparent',
                            // These filter on their own, without anything in the field.
                            (mode === 'empty' || mode === 'filled') && 'text-foreground font-medium',
                        )}
                    >
                        <SelectValue />
                    </SelectTrigger>
                    <SelectContent align="end">
                        {choices.map(({ value, label }) => (
                            <SelectItem key={value} value={value}>
                                {label}
                            </SelectItem>
                        ))}
                    </SelectContent>
                </Select>
            </div>
            {children}
        </Field>
    );
}
