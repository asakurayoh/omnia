import { ChevronDownIcon, XIcon } from 'lucide-react';
import { useRef, useState } from 'react';

import { DatePanel } from '@/components/dates/date-panel';
import { Button } from '@/components/ui/button';
import { controlButton } from '@/components/ui/combobox';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { showDate } from '@/lib/dates';
import { useTranslation } from '@/lib/i18n';
import { hasFinePointer } from '@/lib/pointer';
import { cn, describedByAll } from '@/lib/utils';
import type { DatePrecision } from '@/types';

type Props = {
    id: string;
    /** What it's called; without it, by the label whose id is `<id>-label`. */
    label?: string;
    /** A date as it's stored, or an empty text. */
    value: string;
    onChange: (value: string) => void;
    /** The only precision it takes; without one, each date chooses its own. */
    precision?: DatePrecision | null;
    /** Its label shows it; a button can only say it to screen readers in its description. */
    required?: boolean;
    invalid?: boolean;
    /** The id of a message about it elsewhere in the form. */
    describedBy?: string;
    /** The side of the button that the popover lines up with. */
    align?: 'start' | 'end';
};

/** A date: a button that shows it in words, and opens over the page what chooses it, with another one that empties it. */
export function DateField({
    id,
    label,
    value,
    onChange,
    precision,
    required = false,
    invalid = false,
    describedBy,
    align = 'start',
}: Props) {
    const t = useTranslation();
    const [open, setOpen] = useState(false);
    const trigger = useRef<HTMLButtonElement>(null);
    const content = useRef<HTMLDivElement>(null);

    return (
        <div className="relative min-w-0">
            <Popover open={open} onOpenChange={setOpen}>
                <PopoverTrigger
                    ref={trigger}
                    render={
                        <Button
                            type="button"
                            variant="outline"
                            className={cn(
                                'dark:bg-input/30 dark:hover:bg-input/50 data-open:bg-accent w-full min-w-0 justify-between bg-transparent font-normal has-[>svg]:px-3',
                                value ? 'has-[>svg]:pr-2.5' : 'text-muted-foreground',
                            )}
                        />
                    }
                    id={id}
                    aria-label={label}
                    // Its name, then its date: either would hide the other alone.
                    aria-labelledby={`${label ? id : `${id}-label`} ${id}-date`}
                    aria-describedby={describedByAll(required && `${id}-required`, describedBy)}
                    aria-invalid={invalid}
                >
                    <span id={`${id}-date`} className={cn('truncate', value && 'pr-6')}>
                        {value ? showDate(value, t.locale) : t(`dates.choose_${precision ?? 'day'}`)}
                    </span>
                    <ChevronDownIcon className="text-foreground opacity-50" />
                </PopoverTrigger>
                {required && (
                    <span id={`${id}-required`} hidden>
                        {t('common.required')}
                    </span>
                )}
                <PopoverContent
                    ref={content}
                    align={align}
                    aria-labelledby={label ? id : `${id}-label`}
                    // On a touch screen, a field would open the keyboard over the popover.
                    initialFocus={() =>
                        (hasFinePointer() && content.current?.querySelector<HTMLElement>('[data-starts-focused]')) ||
                        content.current
                    }
                    className="p-3"
                >
                    <DatePanel
                        value={value}
                        onChoose={(date) => {
                            onChange(date);
                            setOpen(false);
                        }}
                        precision={precision}
                    />
                </PopoverContent>
            </Popover>
            {value && (
                <button
                    type="button"
                    aria-label={t('dates.clear')}
                    onClick={() => {
                        onChange('');
                        setOpen(false);
                        trigger.current?.focus();
                    }}
                    className={cn(controlButton, 'absolute top-1.5 right-8')}
                >
                    <XIcon aria-hidden="true" />
                </button>
            )}
        </div>
    );
}
