import type { StatisticsRange } from '@/types';

/** A range as its chart names it: “1965”, “1960–1969”, or “-20 – -11”, whose dash would read as a sign. */
export function rangeLabel({ from, to }: StatisticsRange): string {
    if (from === to) return from;

    return from.startsWith('-') ? `${from} – ${to}` : `${from}–${to}`;
}

/** A month like `2026-12`: “Dec” in a column, “D” in a narrow one, and “December 2026” for screen readers. */
export function monthLabels(month: string, locale: string): { short: string; narrow: string; full: string } {
    const date = new Date(`${month}-01T00:00:00Z`);
    // The month has no time: it is the same everywhere in UTC.
    const format = (options: Intl.DateTimeFormatOptions) =>
        new Intl.DateTimeFormat(locale, { ...options, timeZone: 'UTC' }).format(date);

    return {
        short: format({ month: 'short' }),
        narrow: format({ month: 'narrow' }),
        full: format({ month: 'long', year: 'numeric' }),
    };
}

/** A part of a whole, like “63%”, « 63 % » in French. */
export function percentage(part: number, whole: number, locale: string): string {
    return new Intl.NumberFormat(locale, { style: 'percent' }).format(part / whole);
}

/** How many items there are in all: in every range, or of every type. */
export function totalOf(counted: { count: number }[]): number {
    return counted.reduce((total, { count }) => total + count, 0);
}
