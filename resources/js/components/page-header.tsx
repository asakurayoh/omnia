import type { ReactNode } from 'react';

import { Badge } from '@/components/ui/badge';

interface Props {
    /** A small line above the title. */
    eyebrow?: string;
    title: string;
    count?: number;
    /** The main action of the page. */
    action?: ReactNode;
}

export function PageHeader({ eyebrow, title, count, action }: Props) {
    return (
        <header className="flex flex-wrap items-end justify-between gap-x-4 gap-y-3">
            <div className="min-w-0">
                {eyebrow && <p className="text-xs font-semibold wrap-anywhere text-muted-foreground">{eyebrow}</p>}
                <div className="flex flex-wrap items-center gap-x-2.5 gap-y-1">
                    <h1 className="min-w-0 text-2xl font-bold wrap-anywhere">{title}</h1>
                    {count !== undefined && <Badge>{count}</Badge>}
                </div>
            </div>
            {action && <div className="ml-auto">{action}</div>}
        </header>
    );
}
