import { describe, expect, it } from 'vite-plus/test';

import { acceptedNames, acceptedOf, draftErrors, draftOf, stillAccepted, valuesOf } from '@/lib/item-values';
import type { LinkValue, Property } from '@/types';

const property = (id: string, kind: Property['kind'], required = false): Property => ({
    id,
    label: id,
    slug: id,
    kind,
    required,
});

const book = [property('title', 'text', true), property('year', 'number'), property('read', 'boolean', true)];

const linkValue = (kind: LinkValue['kind'], required = false): LinkValue => ({
    label: 'Role',
    kind,
    entity_type_id: null,
    required,
});

const cast = (associated: LinkValue | null, required = false): Property => ({
    ...property('actors', 'entity', required),
    multiple: true,
    link_value: associated,
});

describe('the draft of a property that links to a single entity', () => {
    const properties = [property('title', 'text'), property('author', 'entity', true)];

    it('is its id, empty without one', () => {
        expect(draftOf(properties, {})).toEqual({ title: '', author: null });

        const draft = draftOf(properties, { title: 'Dune', author: ['frank'] });
        expect(draft).toEqual({ title: 'Dune', author: 'frank' });
        expect(valuesOf(properties, draft)).toEqual({ title: 'Dune', author: ['frank'] });
    });

    it('has no value once empty, which a required property refuses', () => {
        const draft = { title: '', author: null };

        expect(valuesOf(properties, draft)).toEqual({ title: null, author: null });
        expect(draftErrors(properties, draft, () => false)).toEqual({ 'values.author': 'errors.required' });
    });
});

describe('the draft of a property that takes several entities', () => {
    it('is a row for each, in their order, sent as plain ids without a value', () => {
        const draft = draftOf([cast(null)], { actors: ['keanu', 'laurence'] });

        expect(draft).toEqual({
            actors: [
                { key: '0', entity: 'keanu', value: null },
                { key: '1', entity: 'laurence', value: null },
            ],
        });
        expect(valuesOf([cast(null)], draft)).toEqual({ actors: ['keanu', 'laurence'] });
        expect(valuesOf([cast(null)], { actors: [] })).toEqual({ actors: null });
    });

    it('keeps the value of each row, identical rows included, and reads the ids saved before', () => {
        const stored = [{ entity: 'keanu', value: 'Neo' }, { entity: 'keanu', value: 'Neo' }, 'laurence'];
        const draft = draftOf([cast(linkValue('text'))], { actors: stored });

        expect(draft.actors).toEqual([
            { key: '0', entity: 'keanu', value: 'Neo' },
            { key: '1', entity: 'keanu', value: 'Neo' },
            { key: '2', entity: 'laurence', value: '' },
        ]);
        expect(valuesOf([cast(linkValue('text'))], draft)).toEqual({
            actors: [{ entity: 'keanu', value: 'Neo' }, { entity: 'keanu', value: 'Neo' }, { entity: 'laurence' }],
        });
    });

    it('has no entity as its value until one is chosen', () => {
        const stored = { actors: ['keanu'] };

        expect(draftOf([cast(linkValue('entity'))], stored)).toEqual({
            actors: [{ key: '0', entity: 'keanu', value: null }],
        });
    });

    it('sends a number and a yes/no as what they are', () => {
        const row = (value: string | null) => ({ actors: [{ key: '0', entity: 'keanu', value }] });

        expect(valuesOf([cast(linkValue('number'))], row('3'))).toEqual({ actors: [{ entity: 'keanu', value: 3 }] });
        expect(valuesOf([cast(linkValue('boolean'))], row('no'))).toEqual({
            actors: [{ entity: 'keanu', value: false }],
        });
        expect(valuesOf([cast(linkValue('boolean'))], row(null))).toEqual({ actors: [{ entity: 'keanu' }] });
    });

    it('has the errors of each row under its position', () => {
        const rows = (...values: string[]) => ({
            actors: values.map((value, index) => ({ key: String(index), entity: 'keanu', value })),
        });

        expect(draftErrors([cast(linkValue('text', true))], rows('Neo', ' ', ''), () => false)).toEqual({
            'values.actors.1': 'errors.required',
            'values.actors.2': 'errors.required',
        });
        expect(draftErrors([cast(linkValue('number'))], rows('1.5', '', '2'), (name) => name === 'actors.1')).toEqual({
            'values.actors.0': 'errors.whole_number',
            'values.actors.1': 'errors.whole_number',
        });
        expect(draftErrors([cast(linkValue('text', true), true)], { actors: [] }, () => false)).toEqual({
            'values.actors': 'errors.required',
        });
    });
});

describe('the draft of a web address', () => {
    const properties = [property('site', 'url')];
    const errors = (url: string, text = '', required = false) =>
        draftErrors([property('site', 'url', required)], { site: { url, text } }, () => false);

    it('is its two texts, sent as typed, without the one that is empty', () => {
        expect(draftOf(properties, {})).toEqual({ site: { url: '', text: '' } });
        expect(draftOf(properties, { site: { url: 'https://example.com' } })).toEqual({
            site: { url: 'https://example.com', text: '' },
        });

        expect(valuesOf(properties, { site: { url: ' ', text: '' } })).toEqual({ site: null });
        expect(valuesOf(properties, { site: { url: ' example.com ', text: ' ' } })).toEqual({
            site: { url: 'example.com' },
        });
        expect(valuesOf(properties, { site: { url: 'example.com', text: 'Dune' } })).toEqual({
            site: { url: 'example.com', text: 'Dune' },
        });
    });

    it('has an error for each', () => {
        expect(errors('example.com', 'Dune', true)).toEqual({});
        expect(errors('')).toEqual({});
        expect(errors('', '', true)).toEqual({ 'values.site': 'errors.required' });
        expect(errors('', 'Dune')).toEqual({ 'values.site.url': 'errors.required' });
        expect(errors('javascript:alert(1)')).toEqual({ 'values.site.url': 'errors.url' });
        expect(errors(`https://example.com/${'a'.repeat(2028)}`, '😀'.repeat(255))).toEqual({});
        expect(errors(`https://example.com/${'a'.repeat(2029)}`, '😀'.repeat(256))).toEqual({
            'values.site.url': 'errors.too_long',
            'values.site.text': 'errors.too_long',
        });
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

describe('the values accepted despite their format', () => {
    const properties: Property[] = [
        { ...property('isbn', 'text'), rules: { format: 'isbn' } },
        cast({ ...linkValue('text'), rules: { format: 'barcode' } }),
    ];
    const draft = {
        isbn: '978-2-07-036822-7',
        actors: [
            { key: 'a', entity: 'keanu', value: '96385074' },
            { key: 'b', entity: 'keanu', value: '123' },
        ],
    };

    it('are at first those saved without it', () => {
        expect(acceptedOf(properties, draft)).toEqual(['isbn', 'actors:b']);
        expect(acceptedOf(properties, { isbn: '', actors: [] })).toEqual([]);
    });

    it('have no error, unlike the others', () => {
        expect(draftErrors(properties, draft, () => false)).toEqual({
            'values.isbn': 'errors.isbn',
            'values.actors.1': 'errors.barcode',
        });
        expect(draftErrors(properties, draft, () => false, ['isbn'])).toEqual({ 'values.actors.1': 'errors.barcode' });
        expect(draftErrors(properties, draft, () => false, ['isbn', 'actors:b'])).toEqual({});
    });

    it('still have any other error', () => {
        const year = [{ ...property('year', 'number'), rules: { min: 1450, max: 2100 } }];

        expect(draftErrors(year, { year: '19650' }, () => false, ['year'])).toEqual({
            'values.year': 'errors.between?min=1450&max=2100',
        });
    });

    it('are named by the position of their row, which follows it', () => {
        expect(acceptedNames(properties, draft, ['isbn', 'actors:b'])).toEqual(['isbn', 'actors.1']);

        const shorter = draft.actors.slice(1);
        const accepted = stillAccepted(['isbn', 'actors:b'], 'actors', draft.actors, shorter);
        expect(acceptedNames(properties, { ...draft, actors: shorter }, accepted)).toEqual(['isbn', 'actors.0']);
    });

    it('are no longer once they change or go', () => {
        const changed = draft.actors.map((row) => ({ ...row, value: '1234' }));

        expect(stillAccepted(['isbn', 'actors:b'], 'isbn', draft.isbn, '9')).toEqual(['actors:b']);
        expect(stillAccepted(['isbn', 'actors:b'], 'actors', draft.actors, changed)).toEqual(['isbn']);
        expect(stillAccepted(['isbn', 'actors:b'], 'actors', draft.actors, [])).toEqual(['isbn']);
    });
});
