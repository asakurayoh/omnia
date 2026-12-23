import { Fragment } from 'react';

import { type Action, actionColors, type ImageEvent, imageEvents } from '@/components/activity-log/action';
import type { Part } from '@/components/activity-log/diff';
import { useTranslation } from '@/lib/i18n';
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
