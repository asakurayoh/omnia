import { type ComponentProps, createContext } from 'react';

import { RecordLink } from '@/components/record-link';
import type { EntityRef } from '@/lib/item-header';
import { cn } from '@/lib/utils';

/** Where the entities of the titles and the cards inside lead, if anywhere: without it, they are plain text. */
export const EntityHrefContext = createContext<(entity: EntityRef) => string | undefined>(() => undefined);

/**
 * A link to an entity, to what uses it, or to a linked item: discreet, unlike the link to a web address. `solid` is for
 * the table of the entities of a type, whose links are what each row is about.
 */
export function EntityLink({
    solid,
    className,
    ...props
}: Omit<ComponentProps<typeof RecordLink>, 'className'> & { solid?: boolean; className?: string }) {
    return (
        <RecordLink
            className={cn(
                'decoration-muted-foreground/40 focus-visible:ring-ring/50 rounded-sm underline decoration-1 underline-offset-4 outline-none focus-visible:ring-[3px]',
                solid
                    ? 'hover:decoration-foreground focus-visible:decoration-foreground'
                    : 'hover:decoration-foreground/70 focus-visible:decoration-foreground/70 decoration-dotted hover:decoration-solid focus-visible:decoration-solid',
                className,
            )}
            {...props}
        />
    );
}
