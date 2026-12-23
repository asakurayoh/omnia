import type { ActivityEntry } from '@/types';

/** Consecutive entries of the same day, named like “December 22, 2026”. The time zone is the browser's by default. */
export function entriesByDay<T extends Pick<ActivityEntry, 'created_at'>>(
    entries: T[],
    locale: string,
    timeZone?: string,
): { day: string; entries: T[] }[] {
    const format = new Intl.DateTimeFormat(locale, { dateStyle: 'long', timeZone });
    const days: { day: string; entries: T[] }[] = [];
    for (const entry of entries) {
        const day = format.format(new Date(entry.created_at));
        const last = days.at(-1);
        if (last?.day === day) last.entries.push(entry);
        else days.push({ day, entries: [entry] });
    }

    return days;
}
