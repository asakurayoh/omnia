import { describe, expect, it } from 'vite-plus/test';

import { precisionRefusal } from '@/components/types/precision-refusal';
import { translator } from '@/lib/i18n';
import type { DatePrecision, DateUses, LinkValue } from '@/types';

const books = { one: 'book', other: 'books' };
const uses: DateUses[] = [
    { precisions: ['month'], count: 3 },
    { precisions: ['day'], count: 2 },
];

const refusal = (precision: DatePrecision | null, saved = uses) =>
    precisionRefusal({ label: 'First published', rules: precision && { precision } }, saved, books, translator('en'));

describe('precisionRefusal', () => {
    it('says how many have another precision, and which one', () => {
        expect(refusal('year')).toEqual({
            title: 'The precision of First published can’t be set to Year',
            description: '5 books have a more precise date: 3 to the month and 2 to the day.',
        });
        expect(refusal('day')?.description).toBe('3 books have a less precise date: to the month.');
        expect(refusal('month', [{ precisions: ['year'], count: 1 }])?.description).toBe(
            '1 book has a less precise date: to the year.',
        );
        expect(refusal('month', [{ precisions: ['year', 'day'], count: 1 }])?.description).toBe(
            '1 book has a date with another precision: 1 to the year and 1 to the day.',
        );
    });

    it('is about the value associated with the entities when it’s the one that is fixed', () => {
        const linkValue: LinkValue = {
            label: 'Published on',
            kind: 'date',
            entity_type_id: null,
            required: false,
            rules: { precision: 'year' },
        };

        expect(
            precisionRefusal({ label: 'Publishers', link_value: linkValue }, uses, books, translator('en'))?.title,
        ).toBe('The precision of Published on can’t be set to Year');
    });

    it('is nothing without a precision, or when every date has it', () => {
        expect(refusal(null)).toBeUndefined();
        expect(refusal('day', [{ precisions: ['day'], count: 2 }])).toBeUndefined();
    });
});
