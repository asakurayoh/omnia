import { describe, expect, it } from 'vite-plus/test';

import {
    cutDate,
    monthAfter,
    pageOfYear,
    precisionOf,
    refusedDates,
    showDate,
    showDay,
    typedYear,
    writeDate,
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

describe('writeDate', () => {
    it('writes only the parts that are known', () => {
        expect(writeDate({ year: 1965 })).toBe('1965');
        expect(writeDate({ year: 1965, month: 8 })).toBe('1965-08');
        expect(writeDate({ year: 1965, month: 8, day: 1 })).toBe('1965-08-01');
    });

    it('gives an early year its four digits', () => {
        expect(writeDate({ year: 476, month: 9 })).toBe('0476-09');
    });
});

describe('monthAfter', () => {
    it('goes on to the years around', () => {
        expect(monthAfter({ year: 1965, month: 12 }, 1)).toEqual({ year: 1966, month: 1 });
        expect(monthAfter({ year: 1965, month: 1 }, -1)).toEqual({ year: 1964, month: 12 });
        expect(monthAfter({ year: 1965, month: 8 }, -12)).toEqual({ year: 1964, month: 8 });
    });

    it('stops at the first and the last year', () => {
        expect(monthAfter({ year: 1, month: 1 }, -1)).toBeNull();
        expect(monthAfter({ year: 9999, month: 12 }, 1)).toBeNull();
        expect(monthAfter({ year: 9999, month: 3 }, 12)).toBeNull();
    });
});

describe('pageOfYear', () => {
    it('shows the year among the 12, within those a date can have', () => {
        expect(pageOfYear(2026)).toBe(2019);
        expect(pageOfYear(3)).toBe(1);
        expect(pageOfYear(9999)).toBe(9988);
    });
});

describe('typedYear', () => {
    it('reads any year from 1 to 9999', () => {
        expect(['1', '476', '0476', '9999'].map(typedYear)).toEqual([1, 476, 476, 9999]);
    });

    it('is nothing for what isn’t a year', () => {
        for (const typed of ['', '0', '0000', 'abc', '19650', '-5']) expect(typedYear(typed)).toBeNull();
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
