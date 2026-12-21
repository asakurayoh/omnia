import { describe, expect, it } from 'vite-plus/test';

import { draftErrors, draftOf, valuesOf } from '@/lib/item-values';
import type { Property } from '@/types';

const property = (id: string, kind: Property['kind'], required = false): Property => ({
    id,
    label: id,
    slug: id,
    kind,
    required,
});

const book = [property('title', 'text', true), property('year', 'number'), property('read', 'boolean', true)];

describe('the draft of a property that links to entities', () => {
    const properties = [property('title', 'text'), property('author', 'entity', true)];

    it('is a list, empty without a value, and keeps its order', () => {
        expect(draftOf(properties, {})).toEqual({ title: '', author: [] });

        const draft = draftOf(properties, { title: 'Good Omens', author: ['terry', 'neil'] });
        expect(draft).toEqual({ title: 'Good Omens', author: ['terry', 'neil'] });
        expect(valuesOf(properties, draft)).toEqual({ title: 'Good Omens', author: ['terry', 'neil'] });
    });

    it('has no value once empty, which a required property refuses', () => {
        const draft = { title: '', author: [] };

        expect(valuesOf(properties, draft)).toEqual({ title: null, author: null });
        expect(draftErrors(properties, draft, () => false)).toEqual({ 'values.author': 'errors.required' });
    });
});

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
