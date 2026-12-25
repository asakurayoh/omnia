import { describe, expect, it } from 'vite-plus/test';

import {
    cutDate,
    type DateDraft,
    dateOfDraft,
    draftOfDate,
    offeredYears,
    precisionOf,
    refusedDates,
    showDate,
    showDay,
    withParts,
} from '@/lib/dates';
import type { DatePrecision } from '@/types';

import cases from '../../../tests/fixtures/dates.json';

describe('a date', () => {
    // `tests/dates.rs` runs the same cases against `PartialDate`.
    it.each(cases)('$text is read and shown as on the server', ({ text, precision, en, fr }) => {
        expect(precisionOf(text)).toBe(precision);
        expect(showDate(text, 'en')).toBe(en ?? text);
        expect(showDate(text, 'fr')).toBe(fr ?? text);
    });

    it('is cut to the precision of its property', () => {
        expect(cutDate('1965-08-01', { precision: 'year' })).toBe('1965');
        expect(cutDate('1965-08-01', { precision: 'month' })).toBe('1965-08');
        expect(cutDate('1965-08-01', null)).toBe('1965-08-01');
    });
});

describe('draftOfDate', () => {
    it('opens on the day without a value, and on the precision of the value otherwise', () => {
        expect(draftOfDate('')).toEqual({ precision: 'day' });
        expect(draftOfDate('1965')).toEqual({ precision: 'year', year: 1965 });
        expect(draftOfDate('1965-08')).toEqual({ precision: 'month', year: 1965, month: 8 });
        expect(draftOfDate('1965-08-01')).toEqual({ precision: 'day', year: 1965, month: 8, day: 1 });
    });

    it('opens on the fixed precision whatever the value', () => {
        expect(draftOfDate('', 'month').precision).toBe('month');
        expect(draftOfDate('1965-08-01', 'year').precision).toBe('year');
    });
});

describe('dateOfDraft', () => {
    const day: DateDraft = { precision: 'day', year: 1965, month: 8, day: 31 };
    const to = (precision: DatePrecision) => dateOfDraft({ ...day, precision });

    it('is the date at each precision, whose more precise parts come back', () => {
        expect([to('year'), to('month'), to('day')]).toEqual(['1965', '1965-08', '1965-08-31']);
    });

    it('is nothing while a part is missing', () => {
        expect(dateOfDraft({ precision: 'day', year: 1965, month: 8 })).toBeNull();
        expect(dateOfDraft({ precision: 'month', year: 1965 })).toBeNull();
        expect(dateOfDraft({ precision: 'year' })).toBeNull();
    });

    it('has the four digits of an early year', () => {
        expect(dateOfDraft({ precision: 'month', year: 476, month: 9 })).toBe('0476-09');
    });

    it('forgets a day that another month or year doesn’t have', () => {
        expect(dateOfDraft(withParts(day, { month: 7 }))).toBe('1965-07-31');
        expect(withParts(day, { month: 9 })).toEqual({ precision: 'day', year: 1965, month: 9 });
        expect(withParts({ precision: 'day', year: 1964, month: 2, day: 29 }, { year: 1965 }).day).toBeUndefined();
    });
});

describe('offeredYears', () => {
    it('goes from the years to come back to the first printed books, with the year chosen', () => {
        const years = offeredYears('', 2026);
        expect([years[0], years.at(-1)]).toEqual([2036, 1500]);
        expect(offeredYears('', 2026, 476).at(-1)).toBe(476);
        expect(offeredYears('', 2026, 1965)).toEqual(years);
    });

    it('starts with the year typed, then those that start the same way', () => {
        expect(offeredYears('196', 2026)).toEqual([196, 1969, 1968, 1967, 1966, 1965, 1964, 1963, 1962, 1961, 1960]);
        expect(offeredYears('1605', 2026)).toEqual([1605]);
        expect(offeredYears('0476', 2026)).toEqual([476]);
        expect(offeredYears('9999', 2026)).toEqual([9999]);
    });

    it('has none for what isn’t a year', () => {
        for (const typed of ['0', '0000', 'abc', '19650', '-5']) expect(offeredYears(typed, 2026)).toEqual([]);
    });
});

describe('refusedDates', () => {
    const uses = [
        { precisions: ['year'], count: 4 },
        { precisions: ['month'], count: 3 },
        { precisions: ['month', 'day'], count: 1 },
        { precisions: ['day'], count: 1 },
    ] satisfies { precisions: DatePrecision[]; count: number }[];

    it('counts once each item with a date of another precision', () => {
        expect(refusedDates(uses, 'year')).toEqual({
            total: 5,
            byPrecision: [
                { precision: 'month', count: 4 },
                { precision: 'day', count: 2 },
            ],
        });
    });

    it('refuses nothing when every date has the precision', () => {
        expect(refusedDates([uses[0]], 'year')).toEqual({ total: 0, byPrecision: [] });
    });
});

describe('showDay', () => {
    it('is short, in the language and the time zone', () => {
        expect(showDay('2026-03-12T15:00:00Z', 'en', 'America/Montreal')).toBe('Mar 12, 2026');
        expect(showDay('2026-03-12T15:00:00Z', 'fr', 'America/Montreal')).toBe('12 mars 2026');
        expect(showDay('2026-12-24T03:00:00Z', 'en', 'America/Montreal')).toBe('Dec 23, 2026');
        expect(showDay('2026-12-24T03:00:00Z', 'fr', 'America/Montreal')).toBe('23 déc. 2026');
    });
});
