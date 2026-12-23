import { UncopiedHyphens } from '@/components/uncopied-hyphens';
import type { Segment } from '@/lib/item-header';

/** The look of a secondary value beside the normal ones: relative, so it follows the size of the text around it. */
export const secondaryText = 'text-muted-foreground text-[0.85em] font-normal';

/** A title, a subtitle or the entities of a card, their secondary segments smaller and paler. */
export function HeaderText({ segments }: { segments: Segment[] }) {
    return segments.map(({ text, secondary }, index) =>
        secondary ? (
            <span key={index} className={secondaryText}>
                <UncopiedHyphens text={text} />
            </span>
        ) : (
            <UncopiedHyphens key={index} text={text} />
        ),
    );
}
