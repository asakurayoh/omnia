import { Link } from '@inertiajs/react';
import type { ComponentProps } from 'react';

import { cn } from '@/lib/utils';

/** A tab that leads to a page, or to another address of the same one, with how many things it lists. */
export function TabLink({
    label,
    count,
    current,
    className,
    ...props
}: Omit<ComponentProps<typeof Link>, 'children' | 'className'> & {
    label: string;
    count?: number;
    current: boolean;
    className?: string;
}) {
    return (
        <Link
            aria-current={current ? 'page' : undefined}
            className={cn(
                'text-muted-foreground hover:text-foreground aria-[current=page]:border-foreground aria-[current=page]:text-foreground focus-visible:ring-ring/50 flex h-10.5 shrink-0 items-center gap-2 border-b-2 border-transparent px-3 text-sm font-medium whitespace-nowrap transition-colors outline-none focus-visible:ring-[3px] focus-visible:ring-inset',
                className,
            )}
            {...props}
        >
            {label} <span className="text-muted-foreground text-xs font-normal">{count}</span>
        </Link>
    );
}
