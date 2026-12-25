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

/**
 * What the popover of a date field holds: the precision to choose, and each part known so far. Parts more precise than
 * the precision are kept, so that going back to it finds them again.
 */
export type DateDraft = { precision: DatePrecision } & Partial<DateParts>;

/** What the popover opens on: the parts of the value, in the precision that is `fixed`, else its own, else the day. */
export function draftOfDate(value: string, fixed?: DatePrecision | null): DateDraft {
    return { precision: fixed ?? precisionOf(value) ?? 'day', ...parseDate(value) };
}

/** The draft with other parts: a day that the new month doesn't have is forgotten. */
export function withParts(draft: DateDraft, parts: Partial<DateParts>): DateDraft {
    const { day, ...changed } = { ...draft, ...parts };
    const isInMonth = day && changed.year && changed.month && day <= daysInMonth(changed.year, changed.month);

    return isInMonth ? { ...changed, day } : changed;
}

/** The date of the draft as it's stored, or `null` while a part of its precision is missing. */
export function dateOfDraft({ precision, year, month, day }: DateDraft): string | null {
    const parts = [year, month, day].slice(0, datePrecisions.indexOf(precision) + 1);
    if (parts.some((part) => !part)) return null;

    return parts.map((part, index) => String(part).padStart(index === 0 ? 4 : 2, '0')).join('-');
}

/** How far the list of years goes: some to come, and back to the first printed books. Any other can be typed. */
const oldestOffered = 1500;
const yearsToCome = 10;

/**
 * The years to choose from, the latest first: every one that starts with the text typed, after the very year it says.
 * `chosen` is there even when it's out of the list.
 */
export function offeredYears(typed: string, thisYear: number, chosen?: number): number[] {
    const latest = thisYear + yearsToCome;
    const years = Array.from({ length: latest - oldestOffered + 1 }, (_, index) => latest - index);
    const text = typed.trim();
    if (!text) {
        return !chosen || years.includes(chosen) ? years : [...years, chosen].sort((a, b) => b - a);
    }

    const matching = years.filter((year) => String(year).startsWith(text));
    const exact = /^\d{1,4}$/.test(text) ? Number(text) : 0;

    return exact >= firstYear ? [exact, ...matching.filter((year) => year !== exact)] : matching;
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
