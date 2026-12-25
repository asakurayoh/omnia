import { useRef, useState } from 'react';

import {
    Combobox,
    ComboboxContent,
    ComboboxControl,
    ComboboxEmpty,
    ComboboxInput,
    ComboboxItem,
    ComboboxList,
    ComboboxTrigger,
} from '@/components/ui/combobox';
import { offeredYears } from '@/lib/dates';
import { isOne, useTranslation } from '@/lib/i18n';
import { cn } from '@/lib/utils';

type Props = {
    /** The year chosen, or none yet. */
    value: number | undefined;
    onChange: (year: number) => void;
    /** Called once a year is chosen, even the same one again. */
    onChosen?: () => void;
    /** Whether the list is open from the start, in a room of its own that keeps it off what follows. */
    startsOpen?: boolean;
};

/** A year, from a list that filters as one types, or any other typed whole. */
export function YearCombobox({ value, onChange, onChosen, startsOpen = false }: Props) {
    const t = useTranslation();
    const [box, setBox] = useState<HTMLDivElement | null>(null);
    const [typed, setTyped] = useState('');
    const list = useRef<HTMLDivElement>(null);
    const thisYear = new Date().getFullYear();
    const years = offeredYears(typed, thisYear, value);

    /** Puts the year chosen, or the current one, in the middle of the list, once it has its place on the page. */
    const showCurrent = () =>
        requestAnimationFrame(() => {
            const item = list.current?.querySelector<HTMLElement>(`[data-year="${value ?? thisYear}"]`);
            if (!list.current || !item) return;
            list.current.scrollTop = item.offsetTop - (list.current.clientHeight - item.offsetHeight) / 2;
        });

    return (
        <div className={cn(startsOpen && 'h-72')}>
            <Combobox<string>
                value={value ? String(value) : null}
                onValueChange={(year, details) => {
                    // Emptied, the field gets its year back once left.
                    if (year) onChange(Number(year));
                    else details.cancel();
                }}
                items={years.map((year) => ({ value: String(year), label: String(year) }))}
                itemToLabel={(year) => year}
                filter={false}
                autoHighlight
                defaultOpen={startsOpen}
                onQueryChange={(query, { reason }) => {
                    const isTyped = reason === 'input-change';
                    setTyped(isTyped ? query : '');
                    // Typed whole, a year counts without choosing it in the list, so the days beside it are its own.
                    const [year] = offeredYears(query, thisYear);
                    if (isTyped && query.length === 4 && year) onChange(year);
                }}
                onOpenChange={(open, { reason }) => {
                    if (open && reason !== 'input-change') showCurrent();
                    if (!open && reason === 'item-press') onChosen?.();
                }}
                announcement={(change) =>
                    change.type === 'removed'
                        ? null
                        : t(`dates.years_${isOne(change.count, t) ? 'one' : 'other'}`, { count: change.count })
                }
            >
                <ComboboxControl ref={setBox}>
                    <ComboboxInput
                        aria-label={t('dates.year')}
                        inputMode="numeric"
                        maxLength={4}
                        placeholder={t('dates.year')}
                        onFocus={({ currentTarget }: { currentTarget: HTMLInputElement }) => currentTarget.select()}
                    />
                    <ComboboxTrigger aria-label={t('dates.show_years')} />
                </ComboboxControl>
                <ComboboxContent
                    ref={(content: HTMLDivElement | null) => {
                        list.current = content;
                        if (content && startsOpen) showCurrent();
                    }}
                    anchor={box}
                    className="max-h-[min(--spacing(60),var(--available-height))]"
                >
                    <ComboboxEmpty>{({ empty }) => empty && t('dates.no_year')}</ComboboxEmpty>
                    <ComboboxList>
                        {years.map((year) => (
                            <ComboboxItem key={year} value={String(year)} data-year={year}>
                                {year}
                            </ComboboxItem>
                        ))}
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        </div>
    );
}
