import { type KeyboardEvent, useEffect, useRef, useState } from 'react';

import { DateChoices } from '@/components/dates/date-choices';
import { DateSteps } from '@/components/dates/date-steps';
import { Input } from '@/components/ui/input';
import { firstYear, lastYear, pageOfYear, typedYear, yearsPerPage } from '@/lib/dates';
import { useTranslation } from '@/lib/i18n';
import { hasFinePointer } from '@/lib/pointer';

type Props = {
    /** The year it opens on. */
    year: number;
    /** The year chosen, if any. */
    chosen?: number;
    onChoose: (year: number) => void;
    /** Whether it takes the focus once shown, when it replaces what had it. */
    takesFocus?: boolean;
};

/** A year: one of the 12 shown, whose arrows lead to the others, or any typed above them. */
export function YearPicker({ year, chosen, onChoose, takesFocus = false }: Props) {
    const t = useTranslation();
    const [text, setText] = useState(String(year));
    const [first, setFirst] = useState(() => pageOfYear(year));
    const input = useRef<HTMLInputElement>(null);
    const grid = useRef<HTMLDivElement>(null);
    const years = Array.from({ length: yearsPerPage }, (_, index) => first + index);

    useEffect(() => {
        if (!takesFocus) return;
        // On a touch screen, the field would open the keyboard over the years.
        if (hasFinePointer()) input.current?.select();
        else grid.current?.focus();
    }, [takesFocus]);

    const type = (typed: string) => {
        const digits = typed.replace(/\D/g, '');
        setText(digits);
        const year = typedYear(digits);
        // Fewer digits are only the start of a year. Some keyboards of phones have no Enter key: its button is then there.
        if (year && digits.length >= 3) setFirst(pageOfYear(year));
    };

    return (
        <>
            <DateSteps
                previous={{
                    label: t('dates.previous_years'),
                    disabled: first === firstYear,
                    onClick: () => setFirst(Math.max(firstYear, first - yearsPerPage)),
                }}
                next={{
                    label: t('dates.next_years'),
                    disabled: first + yearsPerPage > lastYear,
                    onClick: () => setFirst(Math.min(lastYear - yearsPerPage + 1, first + yearsPerPage)),
                }}
            >
                <Input
                    ref={input}
                    data-starts-focused
                    aria-label={t('dates.year')}
                    inputMode="numeric"
                    autoComplete="off"
                    maxLength={4}
                    value={text}
                    onChange={(event) => type(event.target.value)}
                    onKeyDown={(event: KeyboardEvent) => {
                        if (event.key !== 'Enter') return;
                        // The popover is inside a form, which it would send.
                        event.preventDefault();
                        const year = typedYear(text);
                        if (year) onChoose(year);
                    }}
                    className="h-8 w-16 px-1 text-center font-medium"
                />
            </DateSteps>
            <DateChoices
                ref={grid}
                label={t('dates.year')}
                choices={years.map((year) => ({ value: year, label: year }))}
                chosen={chosen}
                marked={typedYear(text) ?? year}
                onChoose={onChoose}
            />
        </>
    );
}
