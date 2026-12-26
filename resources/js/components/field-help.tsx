import { CircleHelpIcon } from 'lucide-react';
import type { ComponentProps, ReactNode } from 'react';

import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { cn } from '@/lib/utils';

/** The small bubble above what explains a field, which opens it on hover like a hover card, and on tap too. */
export function FieldBubble({
    trigger,
    children,
    className,
    ...props
}: Pick<ComponentProps<typeof PopoverContent>, 'initialFocus' | 'className'> & {
    /** A `PopoverTrigger`. */
    trigger: ReactNode;
    children: ReactNode;
}) {
    return (
        <Popover openOnHover delay={150} closeDelay={100}>
            {trigger}
            <PopoverContent side="top" className={cn('text-muted-foreground text-xs', className)} {...props}>
                <p>{children}</p>
            </PopoverContent>
        </Popover>
    );
}

/** A "?" beside a field's label. Opens on hover like a hover card, and on tap or keyboard too. */
export function FieldHelp({ label, children }: { label: string; children: ReactNode }) {
    return (
        <FieldBubble
            className="w-64"
            trigger={
                <PopoverTrigger
                    aria-label={label}
                    className="text-muted-foreground hover:text-foreground focus-visible:ring-ring/50 inline-flex size-4 items-center justify-center rounded-full outline-none focus-visible:ring-[3px]"
                >
                    <CircleHelpIcon className="size-4" />
                </PopoverTrigger>
            }
        >
            {children}
        </FieldBubble>
    );
}
