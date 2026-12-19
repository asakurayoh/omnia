import * as SegmentedControlPrimitive from '@ui-sdk/react/segmented-control';
import * as React from 'react';

import { cn } from '@/lib/utils';

function SegmentedControl<T extends string = string>({
    className,
    children,
    ...props
}: Omit<React.ComponentProps<typeof SegmentedControlPrimitive.SegmentedControl<T>>, 'className' | 'children'> & {
    className?: string;
    children?: React.ReactNode;
}) {
    return (
        <SegmentedControlPrimitive.SegmentedControl<T>
            className={cn(
                'relative isolate inline-flex items-center overflow-hidden rounded-md border border-input shadow-xs transition-[color,box-shadow] has-focus-visible:border-ring has-focus-visible:ring-[3px] has-focus-visible:ring-ring/50 data-disabled:cursor-not-allowed data-disabled:opacity-50 dark:bg-input/30',
                className,
            )}
            {...props}
        >
            <SegmentedControlPrimitive.SegmentedControlIndicator className="absolute top-(--segmented-control-indicator-top) left-(--segmented-control-indicator-left) -z-10 h-(--segmented-control-indicator-height) w-(--segmented-control-indicator-width) bg-accent transition-[top,left,width,height] duration-200 ease-out not-data-visible:invisible data-[activation-direction=none]:transition-none dark:bg-input/70" />
            {children}
        </SegmentedControlPrimitive.SegmentedControl>
    );
}

function SegmentedControlItem({
    className,
    ...props
}: Omit<React.ComponentProps<typeof SegmentedControlPrimitive.SegmentedControlItem>, 'className'> & {
    className?: string;
}) {
    return (
        <SegmentedControlPrimitive.SegmentedControlItem
            className={cn(
                "relative inline-flex h-9 min-w-9 items-center justify-center gap-2 border-input px-3 text-sm font-medium whitespace-nowrap text-muted-foreground transition-colors outline-none not-first-of-type:border-l data-checked:text-accent-foreground data-disabled:pointer-events-none data-unchecked:hover:bg-accent/50 data-unchecked:hover:text-foreground [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4",
                className,
            )}
            {...props}
        />
    );
}

export { SegmentedControl, SegmentedControlItem };
