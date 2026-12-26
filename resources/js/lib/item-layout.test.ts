import { describe, expect, it } from 'vite-plus/test';

import { fieldChoices } from '@/lib/entity-fields';
import {
    availableProperties,
    boardOf,
    cardAreas,
    editableLayout,
    emptyAreas,
    keepLayout,
    layoutFields,
    settleBoard,
    shownProperties,
    withFields,
    fitsArea,
    reachable,
} from '@/lib/item-layout';
import type { PropertyKind } from '@/types';

const keys = ['title', 'author', 'year', 'publisher', 'summary', 'read'];
const layout = { left: ['publisher'], right: ['read'], wide: ['summary'] };

describe('availableProperties', () => {
    it('lists the properties in no area, in the type’s order', () => {
        expect(availableProperties(keys, layout)).toEqual(['title', 'author', 'year']);
    });

    it('lists every property when nothing is placed', () => {
        expect(availableProperties(keys, emptyAreas())).toEqual(keys);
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

const field = (property: string) => ({ property, prefix: '', suffix: '', secondary: false });

describe('keepLayout', () => {
    const properties = [
        { key: 'title', kind: 'text' as const },
        { key: 'publisher', kind: 'entity' as const, entity_type_id: 'publishers' },
        { key: 'read', kind: 'boolean' as const },
    ];
    const property = (id: string, kind: PropertyKind) => ({ id, label: id, slug: id, kind, required: false });
    const choices = fieldChoices([
        { id: 'publishers', properties: [property('city', 'text'), property('history', 'long_text')] },
    ]);

    it('drops the properties that are gone, with their fields', () => {
        const fields = { publisher: [field('city')], summary: [field('city')] };

        expect(keepLayout({ areas: layout, fields }, properties, choices)).toEqual({
            areas: { left: ['publisher'], right: ['read'], wide: [] },
            fields: { publisher: [field('city')] },
        });
    });

    it('drops the fields that a property no longer offers', () => {
        const kept = (chosen: string[]) =>
            keepLayout({ areas: layout, fields: { publisher: chosen.map(field) } }, properties, choices).fields;

        expect(kept(['city', 'history'])).toEqual({ publisher: [field('city')] });
        expect(kept(['nationality'])).toEqual({});
    });
});

describe('withFields', () => {
    it('sets the fields of a property, which is gone without any', () => {
        const all = { author: [field('name')] };

        expect(withFields(all, 'publisher', [field('city')])).toEqual({ ...all, publisher: [field('city')] });
        expect(withFields(all, 'author', [])).toEqual({});
    });
});

describe('editableLayout', () => {
    it('sets the fields apart from the areas', () => {
        const fields = { publisher: [field('city')] };

        expect(editableLayout({ ...layout, fields })).toEqual({ areas: layout, fields });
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
        expect(cardAreas(null, dune)).toEqual(emptyAreas());
    });

    it('hides empty values, a text of nothing but spaces and a yes/no not set included', () => {
        expect(cardAreas(layout, { publisher: '   ', summary: '', read: undefined })).toEqual(emptyAreas());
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

        const areas = { left: ['k1', 'gone'], right: ['k2'], wide: [] };
        const fields = { k1: [field('city')], gone: [field('city')] };

        expect(layoutFields({ areas, fields }, properties)).toEqual({
            areas: { left: ['publisher'], right: ['read'], wide: [] },
            fields: { publisher: [field('city')] },
        });
    });

    it('keeps the fields of a property that moved to another area, and leaves out those of one off the card', () => {
        const properties = [{ key: 'k1', slug: 'publisher' }];
        const sent = (areas: { left: string[]; wide: string[] }) =>
            layoutFields({ areas, fields: { k1: [field('city')] } }, properties).fields;

        expect(sent({ left: [], wide: ['k1'] })).toEqual({ publisher: [field('city')] });
        expect(sent({ left: [], wide: [] })).toEqual({});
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

    it('names the properties by slug for the server', () => {
        const properties = [
            { key: 'k1', slug: 'birth-year' },
            { key: 'k2', slug: 'biography' },
        ];

        expect(layoutFields({ areas: { list: ['k2', 'gone', 'k1'] }, fields: {} }, properties)).toEqual({
            areas: { list: ['biography', 'birth-year'] },
            fields: {},
        });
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

describe('a gallery in the layout', () => {
    // Those of an item type, in `type-family.tsx`.
    const moves = {
        available: { ArrowDown: ['left', 'right'] },
        left: { ArrowUp: ['left', 'available'], ArrowDown: ['left', 'wide'], ArrowRight: ['right'] },
        right: { ArrowUp: ['right', 'available'], ArrowDown: ['right', 'wide'], ArrowLeft: ['left'] },
        wide: { ArrowUp: ['wide', 'left', 'right'], ArrowDown: ['wide'] },
    };

    it('fits everywhere but in the columns', () => {
        expect(['available', 'left', 'right', 'wide', 'list'].filter((area) => fitsArea(area, 'gallery'))).toEqual([
            'available',
            'wide',
            'list',
        ]);
        expect(fitsArea('left', 'url')).toBe(true);
    });

    it('goes past the columns with the arrow keys', () => {
        expect(reachable(moves, 'available', 'ArrowDown', 'gallery')).toEqual(['wide']);
        expect(reachable(moves, 'wide', 'ArrowUp', 'gallery')).toEqual(['wide', 'available']);
        expect(reachable(moves, 'wide', 'ArrowUp', 'text')).toEqual(['wide', 'left', 'right']);
        expect(reachable(moves, 'wide', 'ArrowLeft', 'gallery')).toEqual([]);
    });

    it('leaves its column when a property becomes one', () => {
        const { areas } = keepLayout(
            { areas: { left: ['a'], right: [], wide: ['b'] }, fields: {} },
            [
                { key: 'a', kind: 'gallery' },
                { key: 'b', kind: 'gallery' },
            ],
            () => [],
        );

        expect(areas).toEqual({ left: [], right: [], wide: ['b'] });
    });
});
