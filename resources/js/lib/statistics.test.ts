import { describe, expect, it } from 'vite-plus/test';

import { monthLabels, percentage, rangeLabel, totalOf } from '@/lib/statistics';

const range = (from: string, to: string, count = 0) => ({ from, to, count });

describe('rangeLabel', () => {
    it('gives both ends, or the only number', () => {
        expect(rangeLabel(range('1960', '1969'))).toBe('1960–1969');
        expect(rangeLabel(range('5', '5'))).toBe('5');
    });

    it('keeps the dash apart from the sign of a negative number', () => {
        expect(rangeLabel(range('-20', '-11'))).toBe('-20 – -11');
        expect(rangeLabel(range('-1', '-1'))).toBe('-1');
    });
});

describe('monthLabels', () => {
    it('names the month in the language, whatever the time zone of the browser', () => {
        expect(monthLabels('2026-01', 'en')).toEqual({ short: 'Jan', narrow: 'J', full: 'January 2026' });
        expect(monthLabels('2026-12', 'fr')).toEqual({ short: 'déc.', narrow: 'D', full: 'décembre 2026' });
    });
});

describe('percentage', () => {
    it('is rounded, as the language writes it', () => {
        expect(percentage(81, 128, 'en')).toBe('63%');
        expect(percentage(81, 128, 'fr').replace(/\s/, ' ')).toBe('63 %');
    });
});

describe('totalOf', () => {
    it('adds the items of every range', () => {
        expect(totalOf([range('2025', '2025', 2), range('2026', '2026', 3)])).toBe(5);
        expect(totalOf([])).toBe(0);
    });
});
