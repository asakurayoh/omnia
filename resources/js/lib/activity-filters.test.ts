import { describe, expect, it } from 'vite-plus/test';

import { daysText, draftsOf, filtersOf, noDrafts, withDays } from '@/lib/activity-filters';

const days = { mode: 'exactly', exactly: '', from: '', to: '' } as const;

describe('draftsOf and filtersOf', () => {
    it.each([
        {},
        { log: 'items', type: '01J', action: 'edited', author: '1', date: '2026-12-18', tz: 'America/Toronto' },
        { from: '2026-12-01', to: '2026-12-18', tz: 'America/Toronto' },
        { to: '2026-12-18' },
    ] as const)('give back the filters of the address: %o', (filters) => {
        expect(JSON.stringify(filtersOf(draftsOf(filters)))).toBe(JSON.stringify(filters));
    });

    it('read what the server sends for no filter', () => {
        const filters = { log: null, type: null, action: null, author: null, date: null, from: null, to: null };

        expect(draftsOf({ ...filters, tz: null })).toEqual(noDrafts);
    });

    it('leave out the time zone without a day, and the days of the other way to filter', () => {
        expect(filtersOf(withDays(noDrafts, { ...days, mode: 'between', exactly: '2026-12-18' }))).toEqual({});
    });
});

describe('withDays', () => {
    it('takes the time zone of the browser', () => {
        const drafts = draftsOf({ date: '2026-12-18', tz: 'Asia/Tokyo' });

        expect(filtersOf(withDays(drafts, { ...days, exactly: '2026-12-19' }))).toEqual({
            date: '2026-12-19',
            tz: Intl.DateTimeFormat().resolvedOptions().timeZone,
        });
    });
});

describe('daysText', () => {
    it('shortens two days', () => {
        expect(daysText('en-CA', '2026-12-18')).toBe('Dec 18, 2026');
        expect(daysText('en-CA', '2026-12-01', '2026-12-18')).toBe('Dec 1 – 18, 2026');
        expect(daysText('en-CA', '2026-11-30', '2026-12-18')).toBe('Nov 30 – Dec 18, 2026');
        expect(daysText('fr-CA', '2026-12-01', '2026-12-18')).toBe('1 – 18 déc. 2026');
    });

    it('keeps two days typed backwards as they are', () => {
        expect(daysText('en-CA', '2026-12-18', '2026-12-01')).toBe('Dec 18, 2026 – Dec 1, 2026');
    });
});
