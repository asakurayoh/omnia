import { usePage } from '@inertiajs/react';
import { Fragment, type ReactNode } from 'react';

import { entriesByDay } from '@/components/activity-log/entries-by-day';
import { dateLocales, type Locale } from '@/lib/i18n';
import type { ActivityEntry } from '@/types';

/** The entries grouped by day, in their order, each as `children` shows it: a list item, like `Entry`. */
export function Days({
    entries,
    children,
}: {
    entries: ActivityEntry[];
    children: (entry: ActivityEntry) => ReactNode;
}) {
    const { locale } = usePage<{ locale: Locale }>().props;

    return (
        <div className="flex flex-col gap-6">
            {entriesByDay(entries, dateLocales[locale]).map(({ day, entries }) => (
                <section key={day} aria-label={day}>
                    <h2 className="text-muted-foreground pb-2 text-sm font-medium">{day}</h2>
                    <ul>
                        {entries.map((entry) => (
                            <Fragment key={entry.id}>{children(entry)}</Fragment>
                        ))}
                    </ul>
                </section>
            ))}
        </div>
    );
}
