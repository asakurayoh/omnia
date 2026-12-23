import { describe, expect, it } from 'vite-plus/test';

import { changedFields, errorsUnder, fieldsUnder, valueAt } from '@/lib/field-errors';

describe('valueAt', () => {
    it('follows a dotted path through objects and lists', () => {
        const data = { header: { templates: [{ title: [] }, { title: [{ prefix: 'n°' }] }] } };

        expect(valueAt(data, 'header.templates.1.title.0.prefix')).toBe('n°');
        expect(valueAt(data, 'header.templates.2.title')).toBeUndefined();
        expect(valueAt(data, 'header.templates.0.title.0.prefix')).toBeUndefined();
    });
});

describe('changedFields', () => {
    it('keeps only the fields whose value changed', () => {
        const before = { values: { title: '', year: '19.5', author: 'Frank Herbert' } };
        const after = { values: { title: '', year: '1989', author: 'Frank Herbert' } };

        expect(changedFields(['values.title', 'values.year'], before, after)).toEqual(['values.year']);
    });

    it('compares by value, not by reference', () => {
        const before = {
            header: { templates: [{ title: [{ property: 'a', prefix: '', suffix: '' }], subtitle: [] }] },
        };
        const after = structuredClone(before);

        expect(changedFields(['header.templates', 'header.templates.0.title'], before, after)).toEqual([]);
    });

    it('changes a list with any of its entries, but not the other entries', () => {
        const before = { properties: [{ slug: 'title' }, { slug: 'title' }] };
        const after = { properties: [{ slug: 'title' }, { slug: 'year' }] };

        expect(changedFields(['properties', 'properties.0.slug', 'properties.1.slug'], before, after)).toEqual([
            'properties',
            'properties.1.slug',
        ]);
    });

    it('changes an entry whose path now leads to another one', () => {
        const before = { header: { templates: [{ title: ['a'] }, { title: [] }] } };
        const after = { header: { templates: [{ title: [] }] } };

        expect(changedFields(['header.templates.1.title'], before, after)).toEqual(['header.templates.1.title']);
    });

    it('keeps a field the data does not hold', () => {
        expect(changedFields(['item_type_id'], { values: {} }, { values: { a: 'b' } })).toEqual([]);
    });
});

describe('fieldsUnder', () => {
    it('keeps the path and the fields under it', () => {
        expect(fieldsUnder(['properties', 'properties.2.slug', 'propertiesX', 'singular'], 'properties')).toEqual([
            'properties',
            'properties.2.slug',
        ]);
    });
});

describe('errorsUnder', () => {
    it('keys the errors under a path by what follows it', () => {
        const errors = { 'title.0.prefix': 'a', 'title.0.fields.1.prefix': 'b', 'title.01.prefix': 'c' };

        expect(errorsUnder(errors, 'title.0')).toEqual({ prefix: 'a', 'fields.1.prefix': 'b' });
    });
});
