import type { RangeDraft } from '@/lib/property-filters';
import { browserTimeZone } from '@/lib/time-zone';
import type { ActivityFilters } from '@/types';

/**
 * The filters of the activity log: what their fields hold, and what the address says of them. The server reads the
 * address in `src/models/activity_filters.rs`.
 */

/** What the fields hold, empty without a filter. */
export type ActivityDrafts = {
    log: string;
    type: string;
    action: string;
    author: string;
    /** Dates like `2026-12-18`. */
    days: RangeDraft;
    /** The time zone of the days. */
    timeZone: string;
};

const anyDay: RangeDraft = { mode: 'exactly', exactly: '', from: '', to: '' };

export const noDrafts: ActivityDrafts = { log: '', type: '', action: '', author: '', days: anyDay, timeZone: '' };

export function draftsOf({ log, type, action, author, date, from, to, tz }: ActivityFilters): ActivityDrafts {
    return {
        log: log ?? '',
        type: type ?? '',
        action: action ?? '',
        author: author ?? '',
        days: { mode: from || to ? 'between' : 'exactly', exactly: date ?? '', from: from ?? '', to: to ?? '' },
        timeZone: tz ?? '',
    };
}

/** Only those that filter something. */
export function filtersOf({ days, timeZone, ...drafts }: ActivityDrafts): ActivityFilters {
    const range = days.mode === 'exactly' ? { date: days.exactly } : { from: days.from, to: days.to };
    const hasDays = Object.values(range).some(Boolean);

    return Object.fromEntries(
        Object.entries({ ...drafts, ...range, tz: hasDays && timeZone }).filter(([, value]) => value),
    );
}

/** Other days, which are those of the browser, as the list groups its entries. */
export function withDays(drafts: ActivityDrafts, days: RangeDraft): ActivityDrafts {
    return { ...drafts, days, timeZone: browserTimeZone() };
}

/** A day like “Dec 18, 2026”, or two like “Dec 1 – 18, 2026”. */
export function daysText(locale: string, from: string, to = from): string {
    // The dates have no time: they are the same everywhere in UTC.
    const format = new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeZone: 'UTC' });
    const [start, end] = [new Date(from), new Date(to)];
    // A range typed backwards has no short form.
    if (end < start) return `${format.format(start)} – ${format.format(end)}`;

    // The spaces around the dash change with the browser.
    return format.formatRange(start, end).replace(/\s*–\s*/, ' – ');
}
