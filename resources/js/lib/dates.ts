import { dateLocales, type Locale } from '@/lib/i18n';
import type { DatePrecision, DateUses, PropertyRules } from '@/types';

/**
 * The dates of a property, only as precise as they were entered: `1965`, `1965-08` or `1965-08-01`. The server reads and
 * shows them the same way, in `src/models/date.rs`; both run the cases of `tests/fixtures/dates.json`.
 */

/** From the least precise to the most. */
export const datePrecisions = ['year', 'month', 'day'] as const satisfies DatePrecision[];

/** The known parts of a date, its month from 1 to 12. */
export type DateParts = { year: number; month?: number; day?: number };

export const firstYear = 1;
export const lastYear = 9999;

export function daysInMonth(year: number, month: number): number {
    const isLeap = year % 4 === 0 && (year % 100 !== 0 || year % 400 === 0);

    return month === 2 ? (isLeap ? 29 : 28) : [4, 6, 9, 11].includes(month) ? 30 : 31;
}

/** The parts of a date as it's stored, or `null` when it's written another way or doesn't exist. */
export function parseDate(text: string): DateParts | null {
    const [, year, month, day] = (/^(\d{4})(?:-(\d{2})(?:-(\d{2}))?)?$/.exec(text) ?? []).map(Number);
    if (!(year >= firstYear)) return null;
    if (Number.isNaN(month)) return { year };
    if (month < 1 || month > 12) return null;
    if (Number.isNaN(day)) return { year, month };

    return day >= 1 && day <= daysInMonth(year, month) ? { year, month, day } : null;
}

export function precisionOf(text: string): DatePrecision | null {
    const date = parseDate(text);

    return date && (date.day ? 'day' : date.month ? 'month' : 'year');
}

export function monthName(month: number, locale: Locale): string {
    return new Intl.DateTimeFormat(locale, { month: 'long', timeZone: 'UTC' }).format(Date.UTC(2000, month - 1));
}

/** A day, only as precise as the rules of its property ask. */
export function cutDate(day: string, rules: PropertyRules | null | undefined): string {
    const lengths = { year: 4, month: 7, day: 10 } as const satisfies Record<DatePrecision, number>;

    return day.slice(0, lengths[rules?.precision ?? 'day']);
}

/** A date in words, like “August 1, 1965” or « 1er août 1965 »; a text that isn't one, as it is. */
export function showDate(text: string, locale: Locale): string {
    const date = parseDate(text);
    if (!date) return text;
    const { year, month, day } = date;
    if (!month) return String(year);
    if (!day) return `${monthName(month, locale)} ${year}`;
    if (locale === 'en') return `${monthName(month, locale)} ${day}, ${year}`;

    return `${day === 1 ? '1er' : day} ${monthName(month, locale)} ${year}`;
}

/** The day of a moment, in short, like “Mar 12, 2026” or « 12 mars 2026 ». The time zone is the browser's by default. */
export function showDay(moment: string, locale: Locale, timeZone?: string): string {
    const format = new Intl.DateTimeFormat(dateLocales[locale], {
        day: 'numeric',
        month: 'short',
        year: 'numeric',
        timeZone,
    });

    return format.format(new Date(moment));
}

/** The date as it's stored. */
export function writeDate({ year, month, day }: DateParts): string {
    return [year, month, day]
        .filter((part) => part !== undefined)
        .map((part, index) => String(part).padStart(index === 0 ? 4 : 2, '0'))
        .join('-');
}

/** The month that is `count` months after another one, or before it, or `null` when no date can have it. */
export function monthAfter(
    { year, month }: Required<Omit<DateParts, 'day'>>,
    count: number,
): Required<Omit<DateParts, 'day'>> | null {
    const months = year * 12 + month - 1 + count;
    const after = { year: Math.floor(months / 12), month: (months % 12) + 1 };

    return after.year >= firstYear && after.year <= lastYear ? after : null;
}

/** How many years a date field shows at once. */
export const yearsPerPage = 12;

/** The first of the years shown around `year`, with more of those before it than after. */
export function pageOfYear(year: number): number {
    return Math.min(lastYear - yearsPerPage + 1, Math.max(firstYear, year - 7));
}

/** The year that a text says, or `null` when it isn't one. */
export function typedYear(text: string): number | null {
    return /^\d{1,4}$/.test(text) && Number(text) >= firstYear ? Number(text) : null;
}

/** How many items, or entities, have dates that a fixed precision would refuse, in all and by precision. */
export function refusedDates(
    uses: DateUses[],
    precision: DatePrecision,
): { total: number; byPrecision: { precision: DatePrecision; count: number }[] } {
    const refused = uses.filter(({ precisions }) => precisions.some((used) => used !== precision));
    const sum = (counted: DateUses[]) => counted.reduce((total, { count }) => total + count, 0);

    return {
        total: sum(refused),
        byPrecision: datePrecisions
            .filter((other) => other !== precision)
            .map((other) => ({
                precision: other,
                count: sum(refused.filter(({ precisions }) => precisions.includes(other))),
            }))
            .filter(({ count }) => count > 0),
    };
}
