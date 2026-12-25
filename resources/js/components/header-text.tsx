import { Fragment, useContext } from 'react';

import { EntityHrefContext, EntityLink } from '@/components/entities/entity-link';
import { UncopiedHyphens } from '@/components/uncopied-hyphens';
import type { Segment } from '@/lib/item-header';

/** The look of a secondary value beside the normal ones: relative, so it follows the size of the text around it. */
export const secondaryText = 'text-muted-foreground text-[0.85em] font-normal';

/**
 * A title, a subtitle or the entities of a card, their secondary segments smaller and paler. The entities are links
 * where `EntityHrefContext` says what they lead to, and the titles of linked items lead to their pages.
 */
export function HeaderText({ segments }: { segments: Segment[] }) {
    const hrefOf = useContext(EntityHrefContext);

    return segments.map(({ text, secondary, entity, item }, index) => {
        const href = item ? `/items/${item}` : entity && hrefOf(entity);
        const shown = <UncopiedHyphens text={text} />;
        const content = href ? <EntityLink href={href}>{shown}</EntityLink> : shown;

        return secondary ? (
            <span key={index} className={secondaryText}>
                {content}
            </span>
        ) : (
            <Fragment key={index}>{content}</Fragment>
        );
    });
}
