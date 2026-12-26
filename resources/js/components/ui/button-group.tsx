import * as React from 'react';

import { Separator } from '@/components/ui/separator';
import { cn } from '@/lib/utils';

/**
 * Joins controls into one: only its outer corners are round, and controls with a border share one. The popup of a control,
 * which UI SDK renders beside it, keeps its own shape, and the hidden field of a select doesn't count.
 */
function ButtonGroup({ className, ...props }: React.ComponentProps<'div'>) {
    return (
        <div
            role="group"
            data-slot="button-group"
            className={cn(
                'flex w-fit items-stretch [&>*]:focus-visible:relative [&>*]:focus-visible:z-10 [&>*:not(:first-child,[popover])]:rounded-l-none [&>*:not(:first-child,[popover])]:border-l-0 [&>*:not([popover]):has(~:not([popover],[aria-hidden=true]))]:rounded-r-none',
                className,
            )}
            {...props}
        />
    );
}

/** The line between two controls without a border, like filled buttons. */
function ButtonGroupSeparator({ className, ...props }: React.ComponentProps<typeof Separator>) {
    return (
        <Separator
            orientation="vertical"
            className={cn('bg-input self-stretch data-[orientation=vertical]:h-auto', className)}
            {...props}
        />
    );
}

export { ButtonGroup, ButtonGroupSeparator };
