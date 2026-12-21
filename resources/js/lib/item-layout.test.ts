import { describe, expect, it } from 'vite-plus/test';

import {
    availableProperties,
    boardOf,
    cardAreas,
    emptyLayout,
    keepProperties,
    layoutFields,
    settleBoard,
    shownProperties,
} from '@/lib/item-layout';

const keys = ['title', 'author', 'year', 'publisher', 'summary', 'read'];
const layout = { left: ['publisher'], right: ['read'], wide: ['summary'] };

describe('availableProperties', () => {
    it('lists the properties in no area, in the type’s order', () => {
        expect(availableProperties(keys, layout)).toEqual(['title', 'author', 'year']);
    });

    it('lists every property when nothing is placed, stored or not', () => {
        expect(availableProperties(keys, null)).toEqual(keys);
        expect(availableProperties(keys, emptyLayout())).toEqual(keys);
    });

    it('makes a new property available, without changing the layout', () => {
        expect(availableProperties([...keys, 'pages'], layout)).toEqual(['title', 'author', 'year', 'pages']);
    });

    it('follows the new order of the properties, leaving the placed ones where they are', () => {
        expect(availableProperties(['year', 'read', 'title', 'publisher', 'author', 'summary'], layout)).toEqual([
            'year',
            'title',
            'author',
        ]);
    });
});

describe('keepProperties', () => {
    it('drops the properties that are gone', () => {
        expect(keepProperties(layout, ['title', 'publisher', 'read'])).toEqual({
            left: ['publisher'],
            right: ['read'],
            wide: [],
        });
    });
});

describe('settleBoard', () => {
    it('puts a property dropped in Available properties back in the type’s order', () => {
        const dropped = {
            available: ['summary', 'title', 'author', 'year'],
            left: ['publisher'],
            right: ['read'],
            wide: [],
        };

        expect(settleBoard(dropped, keys)).toEqual({
            available: ['title', 'author', 'year', 'summary'],
            left: ['publisher'],
            right: ['read'],
            wide: [],
        });
    });

    it('keeps the order within an area', () => {
        const board = { ...boardOf(keys, layout), left: ['author', 'publisher'], available: ['title', 'year'] };

        expect(settleBoard(board, keys).left).toEqual(['author', 'publisher']);
    });
});

describe('cardAreas', () => {
    const dune = { title: 'Dune', author: 'Frank Herbert', publisher: 'Chilton Books', summary: 'Spice.', read: true };

    it('shows the placed properties with a value, in their area’s order', () => {
        expect(cardAreas({ ...layout, left: ['year', 'publisher', 'title'] }, dune)).toEqual({
            left: ['publisher', 'title'],
            right: ['read'],
            wide: ['summary'],
        });
    });

    it('shows a property placed in an area even when the header uses it too', () => {
        expect(cardAreas({ left: ['title'], right: [], wide: [] }, dune).left).toEqual(['title']);
    });

    it('never shows an available property', () => {
        expect(Object.values(cardAreas(layout, dune)).flat()).not.toContain('author');
    });

    it('shows nothing without a layout', () => {
        expect(cardAreas(null, dune)).toEqual(emptyLayout());
    });

    it('hides empty values, a text of nothing but spaces and a yes/no not set included', () => {
        expect(cardAreas(layout, { publisher: '   ', summary: '', read: undefined })).toEqual(emptyLayout());
    });

    it('counts zero and false as values', () => {
        expect(cardAreas({ left: ['year'], right: ['read'], wide: [] }, { year: 0, read: false })).toEqual({
            left: ['year'],
            right: ['read'],
            wide: [],
        });
    });
});

describe('layoutFields', () => {
    it('names the properties by slug and leaves out the keys that are gone', () => {
        const properties = [
            { key: 'k1', slug: 'publisher' },
            { key: 'k2', slug: 'read' },
        ];

        expect(layoutFields({ left: ['k1', 'gone'], right: ['k2'], wide: [] }, properties)).toEqual({
            left: ['publisher'],
            right: ['read'],
            wide: [],
        });
    });
});

describe('a layout with a single list, as for entity types', () => {
    const author = ['name', 'nationality', 'birth-year', 'biography'];
    const list = { list: ['biography', 'birth-year'] };

    it('leaves the other properties available', () => {
        expect(boardOf(author, list)).toEqual({
            available: ['name', 'nationality'],
            list: ['biography', 'birth-year'],
        });
        expect(availableProperties(author, { list: [] })).toEqual(author);
    });

    it('keeps the order of the list, and the type’s order for the available properties', () => {
        const dropped = { available: ['biography', 'nationality'], list: ['birth-year', 'name'] };

        expect(settleBoard(dropped, author)).toEqual({
            available: ['nationality', 'biography'],
            list: ['birth-year', 'name'],
        });
    });

    it('drops the properties that are gone', () => {
        expect(keepProperties(list, ['name', 'birth-year'])).toEqual({ list: ['birth-year'] });
    });

    it('names the properties by slug for the server', () => {
        const properties = [
            { key: 'k1', slug: 'birth-year' },
            { key: 'k2', slug: 'biography' },
        ];

        expect(layoutFields({ list: ['k2', 'gone', 'k1'] }, properties)).toEqual({ list: ['biography', 'birth-year'] });
    });

    it('shows the properties with a value, in the list’s order', () => {
        const herbert = { name: 'Frank Herbert', nationality: ' ', 'birth-year': 0, biography: 'A writer.' };

        expect(shownProperties(['biography', 'nationality', 'birth-year', 'name'], herbert)).toEqual([
            'biography',
            'birth-year',
            'name',
        ]);
    });
});
