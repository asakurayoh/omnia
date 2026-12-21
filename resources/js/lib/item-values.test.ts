import { describe, expect, it } from 'vite-plus/test';

import { draftErrors } from '@/lib/item-values';
import type { Property } from '@/types';

const property = (id: string, kind: Property['kind'], required = false): Property => ({
    id,
    label: id,
    slug: id,
    kind,
    required,
});

const book = [property('title', 'text', true), property('year', 'number'), property('read', 'boolean', true)];

describe('draftErrors', () => {
    it('finds every error at once, keyed like the server', () => {
        expect(draftErrors(book, { title: ' ', year: '19.5', read: null }, () => false)).toEqual({
            'values.title': 'errors.required',
            'values.year': 'errors.whole_number',
            'values.read': 'errors.required',
        });
    });

    it('accepts whole numbers and empty optional fields', () => {
        expect(draftErrors(book, { title: 'Dune', year: '1965', read: 'no' }, () => false)).toEqual({});
        expect(draftErrors(book, { title: 'Dune', year: '', read: 'yes' }, () => false)).toEqual({});
    });

    it('takes text a number input cannot read for a number that is not whole, even when required', () => {
        const required = [property('year', 'number', true)];

        expect(draftErrors(required, { year: '' }, (id) => id === 'year')).toEqual({
            'values.year': 'errors.whole_number',
        });
        expect(draftErrors(required, { year: '' }, () => false)).toEqual({ 'values.year': 'errors.required' });
    });
});
