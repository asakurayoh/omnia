import { Link } from '@inertiajs/react';
import { createContext, type ReactNode } from 'react';

import type { EntityRef } from '@/lib/item-header';

/** Where the entities of the titles and the cards inside lead, if anywhere: without it, they are plain text. */
export const EntityHrefContext = createContext<(entity: EntityRef) => string | undefined>(() => undefined);

/** A link to an entity, or to what uses it: discreet, unlike the link to a web address. */
export function EntityLink({ href, children }: { href: string; children: ReactNode }) {
    return (
        <Link
            href={href}
            className="decoration-muted-foreground/40 hover:decoration-foreground/70 focus-visible:decoration-foreground/70 focus-visible:ring-ring/50 rounded-sm underline decoration-dotted decoration-1 underline-offset-4 outline-none hover:decoration-solid focus-visible:ring-[3px] focus-visible:decoration-solid"
        >
            {children}
        </Link>
    );
}
