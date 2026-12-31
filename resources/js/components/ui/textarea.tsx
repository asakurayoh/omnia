import type { ComponentProps } from 'react';

import { cn } from '@/lib/utils';

/** An `Input` for several lines, which grows with its text. */
export function Textarea({ className, ...props }: ComponentProps<'textarea'>) {
    return (
        <textarea
            rows={3}
            className={cn(
                // Below 16 px, iPhones zoom in on the field that gets the focus.
                'field-sizing-content min-h-20 w-full min-w-0 rounded-md border border-input bg-card px-3 py-1.5 text-base placeholder:text-muted-foreground disabled:opacity-50 aria-invalid:border-destructive lg:text-sm',
                className,
            )}
            {...props}
        />
    );
}
