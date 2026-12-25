import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { actionColors, actionOf, iconOf } from '@/components/activity-log/action';
import { details, type TypeNames } from '@/components/activity-log/activity-entry';
import { Change, GalleryChange, ImageChange } from '@/components/activity-log/change';
import { dateLocales, type Locale, useTranslation } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { LoggedChange } from '@/types';

const noTypeNames: TypeNames = { itemTypes: new Map(), entityTypes: new Map() };

/** An entry in its day: an icon in the color of its action, `heading`, its time, and what changed under them. */
export function Entry({
    entry,
    heading,
    typeNames = noTypeNames,
}: {
    entry: LoggedChange;
    heading: ReactNode;
    /** Only for the entries about types and properties: those of an item or an entity keep the names they need. */
    typeNames?: TypeNames;
}) {
    const t = useTranslation();
    const { locale } = usePage<{ locale: Locale }>().props;
    const { changes, notes } = details(entry, t, typeNames);
    const Icon = iconOf(entry.event);
    const time = new Intl.DateTimeFormat(dateLocales[locale], { timeStyle: 'short' });

    return (
        <li className="flex gap-3 border-t py-3">
            <span
                aria-hidden
                className={cn(
                    'flex size-7 shrink-0 items-center justify-center rounded-md [&>svg]:size-3.5',
                    actionColors[actionOf(entry.event)],
                )}
            >
                <Icon />
            </span>
            <div className="flex min-w-0 flex-1 flex-col gap-1 text-sm">
                <div className="flex items-baseline justify-between gap-3">
                    <p className="min-w-0 pt-1 wrap-anywhere">{heading}</p>
                    <time dateTime={entry.created_at} className="text-muted-foreground shrink-0 text-xs">
                        {time.format(new Date(entry.created_at))}
                    </time>
                </div>
                {changes.length > 0 && (
                    <dl className="flex flex-col gap-0.5">
                        {changes.map(({ key, label, ...change }) => (
                            <div
                                key={key}
                                className="grid grid-cols-[5.5rem_minmax(0,1fr)] gap-x-3 leading-6 wrap-anywhere sm:grid-cols-[8rem_minmax(0,1fr)]"
                            >
                                <dt className="text-muted-foreground">{label}</dt>
                                <dd className="pr-1">
                                    {'image' in change ? (
                                        <ImageChange event={change.image} />
                                    ) : 'gallery' in change ? (
                                        <GalleryChange gallery={change.gallery} />
                                    ) : (
                                        <Change parts={change.parts} />
                                    )}
                                </dd>
                            </div>
                        ))}
                    </dl>
                )}
                {notes.map((note) => (
                    <p key={note} className="text-muted-foreground text-xs wrap-anywhere">
                        {note}
                    </p>
                ))}
            </div>
        </li>
    );
}
