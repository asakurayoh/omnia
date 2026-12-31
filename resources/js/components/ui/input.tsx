import type { ComponentProps } from 'react';

import { cn } from '@/lib/utils';

export function Input({ className, ...props }: ComponentProps<'input'>) {
    return (
        <input
            className={cn(
                // Below 16 px, iPhones zoom in on the field that gets the focus.
                'min-h-11 w-full min-w-0 rounded-md border border-input bg-card px-3 py-1.5 text-base placeholder:text-muted-foreground disabled:opacity-50 aria-invalid:border-destructive lg:min-h-9 lg:text-sm',
                className,
            )}
            {...props}
        />
    );
}
