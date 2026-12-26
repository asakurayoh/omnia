import { Fragment } from 'react';

import { type Action, actionColors, type ImageEvent, imageEvents } from '@/components/activity-log/action';
import type { GalleryCounts } from '@/components/activity-log/activity-entry';
import type { Part } from '@/components/activity-log/diff';
import { isOne, useTranslation } from '@/lib/i18n';
import { cn } from '@/lib/utils';

const pill = 'box-decoration-clone rounded-sm px-1 py-0.5';

/**
 * A change: what is gone struck through on red, what is new on green. Screen readers rarely announce `del` and `ins`,
 * so each says which it is. A whole value replaced by another has an arrow between them.
 */
export function Change({ parts }: { parts: Part[] }) {
    const t = useTranslation();
    const isReplaced = parts.length === 2 && parts[0].type === 'removed' && parts[1].type === 'added';

    return (
        <span className="leading-6 whitespace-pre-line">
            {parts.map(({ type, text }, index) => (
                <Fragment key={index}>
                    {isReplaced && index === 1 && (
                        <span aria-hidden className="text-muted-foreground">
                            {' → '}
                        </span>
                    )}
                    {type === 'same' && text}
                    {type === 'removed' && (
                        <del>
                            <span className="sr-only">{t('activity.diff_removed')} </span>
                            <Colored text={text} action="deleted" />
                        </del>
                    )}
                    {type === 'added' && (
                        <ins className="no-underline">
                            <span className="sr-only">{t('activity.diff_added')} </span>
                            <Colored text={text} action="added" />
                        </ins>
                    )}
                </Fragment>
            ))}
        </span>
    );
}

/** The text on the color of the action, but for the empty lines between its paragraphs. */
function Colored({ text, action }: { text: string; action: Action }) {
    return text.split(/(\n\s*\n)/).map((paragraph, index) =>
        paragraph.trim() === '' ? (
            paragraph
        ) : (
            <span key={index} className={cn(pill, actionColors[action])}>
                {paragraph}
            </span>
        ),
    );
}

/** What happened to an image, which has no value to show, in the color of the action. */
export function ImageChange({ event }: { event: ImageEvent }) {
    const t = useTranslation();
    const { action, label } = imageEvents[event];

    return <span className={cn(pill, actionColors[action])}>{t(label)}</span>;
}

/** How many images a gallery gained, then lost, like “2 images added, 1 removed”, each in the color of its action. */
export function GalleryChange({ gallery: { added, removed } }: { gallery: GalleryCounts }) {
    const t = useTranslation();
    // Only the first count says what it counts.
    const removedKey = added > 0 ? 'activity.gallery_also_removed' : 'activity.gallery_removed';

    return (
        <span className="leading-6">
            {added > 0 && (
                <span className={cn(pill, actionColors.added)}>
                    {t(`activity.gallery_added_${isOne(added, t) ? 'one' : 'other'}`, { count: added })}
                </span>
            )}
            {added > 0 && removed > 0 && ', '}
            {removed > 0 && (
                <span className={cn(pill, actionColors.deleted)}>
                    {t(`${removedKey}_${isOne(removed, t) ? 'one' : 'other'}`, { count: removed })}
                </span>
            )}
        </span>
    );
}
