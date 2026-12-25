import * as React from 'react';
import { type DayButton, DayPicker, getDefaultClassNames } from 'react-day-picker';

import { buttonVariants } from '@/components/ui/button';
import { cn } from '@/lib/utils';

/**
 * The days of a month, without its name nor arrows to the others: what is around it chooses the month. From shadcn's
 * calendar, for single days only.
 */
function Calendar({
    className,
    classNames,
    showOutsideDays = true,
    components,
    ...props
}: React.ComponentProps<typeof DayPicker>) {
    const defaultClassNames = getDefaultClassNames();

    return (
        <DayPicker
            showOutsideDays={showOutsideDays}
            hideNavigation
            className={cn('w-full [--cell-size:--spacing(8)]', className)}
            classNames={{
                root: cn('w-full', defaultClassNames.root),
                month: cn('flex w-full flex-col', defaultClassNames.month),
                month_caption: 'sr-only',
                month_grid: cn('w-full border-collapse', defaultClassNames.month_grid),
                weekdays: cn('flex', defaultClassNames.weekdays),
                weekday: cn(
                    'flex-1 text-[0.8rem] font-normal text-muted-foreground select-none',
                    defaultClassNames.weekday,
                ),
                week: cn('mt-1 flex w-full', defaultClassNames.week),
                day: cn('group/day relative h-full w-full p-0 text-center select-none', defaultClassNames.day),
                today: cn('rounded-md bg-accent text-accent-foreground', defaultClassNames.today),
                outside: cn('text-muted-foreground', defaultClassNames.outside),
                disabled: cn('text-muted-foreground opacity-50', defaultClassNames.disabled),
                hidden: cn('invisible', defaultClassNames.hidden),
                ...classNames,
            }}
            components={{ DayButton: CalendarDayButton, ...components }}
            {...props}
        />
    );
}

function CalendarDayButton({ className, day, modifiers, ...props }: React.ComponentProps<typeof DayButton>) {
    const ref = React.useRef<HTMLButtonElement>(null);
    React.useEffect(() => {
        if (modifiers.focused) ref.current?.focus();
    }, [modifiers.focused]);

    return (
        <button
            ref={ref}
            type="button"
            data-day={day.isoDate}
            data-selected={modifiers.selected || undefined}
            className={cn(
                buttonVariants({ variant: 'ghost', size: 'icon' }),
                'h-(--cell-size) w-full min-w-(--cell-size) leading-none font-normal data-selected:bg-primary data-selected:text-primary-foreground dark:hover:text-accent-foreground dark:data-selected:hover:text-primary-foreground data-selected:hover:bg-primary/90',
                className,
            )}
            {...props}
        />
    );
}

export { Calendar, CalendarDayButton };
