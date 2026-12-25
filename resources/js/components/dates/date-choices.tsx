import type { Ref } from 'react';

import { Button } from '@/components/ui/button';
import { cn } from '@/lib/utils';

type Props = {
    ref?: Ref<HTMLDivElement>;
    label: string;
    choices: { value: number; label: string | number }[];
    chosen?: number;
    /** One that stands out without being chosen. */
    marked?: number;
    onChoose: (value: number) => void;
};

/** The 12 months, or 12 years, to choose from. */
export function DateChoices({ ref, label, choices, chosen, marked, onChoose }: Props) {
    return (
        <div ref={ref} role="group" aria-label={label} tabIndex={-1} className="grid grid-cols-3 gap-1 outline-none">
            {choices.map(({ value, label }) => (
                <Button
                    key={value}
                    type="button"
                    variant={value === chosen ? 'default' : 'ghost'}
                    aria-pressed={value === chosen}
                    onClick={() => onChoose(value)}
                    className={cn('px-1 font-normal capitalize', value === marked && value !== chosen && 'bg-accent')}
                >
                    {label}
                </Button>
            ))}
        </div>
    );
}
