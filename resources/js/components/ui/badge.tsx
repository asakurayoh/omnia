import type { ComponentProps } from 'react';

import { cn } from '@/lib/utils';

export function Badge({ className, ...props }: ComponentProps<'span'>) {
    return (
        <span
            className={cn(
                'inline-flex items-center rounded-full bg-badge px-2.5 py-0.5 text-xs font-semibold text-badge-foreground',
                className,
            )}
            {...props}
        />
    );
}
