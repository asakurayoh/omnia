import { expect, it } from 'vite-plus/test';

import { entriesByDay } from '@/components/activity-log/entries-by-day';

const entries = ['2026-12-22T15:10:00Z', '2026-12-22T03:30:00Z', '2026-12-21T20:12:00Z'].map((created_at) => ({
    created_at,
}));
const counts = (locale: string, timeZone: string) =>
    entriesByDay(entries, locale, timeZone).map(({ day, entries }) => [day, entries.length]);

it('groups the entries by the day they have in the time zone', () => {
    expect(counts('en-CA', 'UTC')).toEqual([
        ['December 22, 2026', 2],
        ['December 21, 2026', 1],
    ]);
    expect(counts('fr-CA', 'America/Toronto')).toEqual([
        ['22 décembre 2026', 1],
        ['21 décembre 2026', 2],
    ]);
});
