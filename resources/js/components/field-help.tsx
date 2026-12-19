import { CircleHelpIcon } from 'lucide-react';
import type { ReactNode } from 'react';

import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';

/** A "?" beside a field's label. Opens on hover like a hover card, and on tap or keyboard too. */
export function FieldHelp({ label, children }: { label: string; children: ReactNode }) {
    return (
        <Popover openOnHover delay={150} closeDelay={100}>
            <PopoverTrigger
                aria-label={label}
                className="text-muted-foreground hover:text-foreground focus-visible:ring-ring/50 inline-flex size-4 items-center justify-center rounded-full outline-none focus-visible:ring-[3px]"
            >
                <CircleHelpIcon className="size-4" />
            </PopoverTrigger>
            <PopoverContent side="top" className="text-muted-foreground w-64 text-xs">
                <p>{children}</p>
            </PopoverContent>
        </Popover>
    );
}
