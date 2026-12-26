import { beforeEach, describe, expect, it, vi } from 'vite-plus/test';

import {
    bulkEditable,
    alreadyLinked,
    commonProperties,
    forgetSelections,
    mostSelected,
    onSelectionChange,
    selectionKey,
    storedSelection,
    storeSelection,
    withMatches,
} from '@/lib/item-selection';
import type { Property } from '@/types';

const ids = (count: number, prefix = 'item') => Array.from({ length: count }, (_, index) => `${prefix}-${index}`);

const property = (id: string, shared: string | null, required = false): Property => ({
    id,
    label: id,
    slug: id,
    kind: 'entity',
    required,
    shared_property_id: shared,
});

describe('storeSelection', () => {
    beforeEach(() => {
        const kept: Record<string, string> = {};
        // `Object.keys` only sees what is kept, as with a browser's storage.
        const storage = Object.create({
            getItem: (key: string) => kept[key] ?? null,
            setItem: (key: string, value: string) => {
                kept[key] = value;
                storage[key] = value;
            },
            removeItem: (key: string) => {
                delete kept[key];
                delete storage[key];
            },
        });
        vi.stubGlobal('window', { sessionStorage: storage });

        return () => vi.unstubAllGlobals();
    });

    it('keeps one selection for each user and each list', () => {
        storeSelection(selectionKey(1, 'all'), ['dune']);
        storeSelection(selectionKey(1, 'books'), []);

        expect(storedSelection(selectionKey(1, 'all'))).toBe('["dune"]');
        expect(storedSelection(selectionKey(1, 'books'))).toBe('[]');
        expect(storedSelection(selectionKey(2, 'all'))).toBeNull();
    });

    it('forgets them all at once, and nothing else', () => {
        const listener = vi.fn();
        window.sessionStorage.setItem('other', 'kept');
        storeSelection(selectionKey(1, 'all'), ['dune']);
        const stop = onSelectionChange(listener);
        forgetSelections();
        forgetSelections();
        stop();

        expect(storedSelection(selectionKey(1, 'all'))).toBeNull();
        expect(window.sessionStorage.getItem('other')).toBe('kept');
        expect(listener).toHaveBeenCalledOnce();
    });
});

describe('withMatches', () => {
    it('adds what matches to what was selected', () => {
        expect(withMatches(['a', 'b'], ['b', 'c'])).toEqual(['a', 'b', 'c']);
    });

    it('removes what matches once it is all selected', () => {
        expect(withMatches(['a', 'b', 'c'], ['b', 'c'])).toEqual(['a']);
    });

    it('refuses more than an action takes', () => {
        expect(withMatches([], ids(mostSelected))).toHaveLength(mostSelected);
        expect(withMatches(['other'], ids(mostSelected))).toBeNull();
    });
});

describe('commonProperties', () => {
    const books = { properties: [property('title', null), property('books-year', 'year'), property('isbn', 'isbn')] };
    const films = { properties: [property('films-year', 'year', true), property('title', null)] };

    it('has only the shared properties of every type, required when one of them requires it', () => {
        expect(commonProperties([books, films])).toEqual(
            [property('year', 'year', true)].map((year) => ({
                ...year,
                label: 'books-year',
                slug: 'books-year',
            })),
        );
    });

    it('has those of a single type, and none without a type', () => {
        expect(commonProperties([books]).map(({ id }) => id)).toEqual(['year', 'isbn']);
        expect(commonProperties([])).toEqual([]);
    });
});

describe('alreadyLinked', () => {
    const types = new Map([['books', { properties: [property('books-author', 'author')] }]]);
    const item = (id: string, links: string[]) => ({
        id,
        item_type_id: 'books',
        title: id,
        links: { 'books-author': links },
        linked_by: [],
    });
    const items = [item('omens', ['pratchett', 'gaiman']), item('dune', ['herbert']), item('coraline', ['gaiman'])];

    it('finds the items with every entity added, by their property or the one it shares', () => {
        const found = (property: string, added: string[]) =>
            alreadyLinked(items, types, property, added).map(({ id }) => id);

        expect(found('author', ['gaiman'])).toEqual(['omens', 'coraline']);
        expect(found('books-author', ['gaiman', 'pratchett'])).toEqual(['omens']);
        expect(found('author', [])).toEqual([]);
    });

    it('tells apart the values associated with an entity', () => {
        const added = [{ entity: 'gaiman', value: 'Writer' }];

        expect(alreadyLinked(items, types, 'author', added)).toEqual([]);
    });
});

it('leaves the galleries and the links to items out of what several items can get', () => {
    const property = (kind: 'text' | 'gallery' | 'item') => ({
        id: kind,
        label: kind,
        slug: kind,
        kind,
        required: false,
    });

    expect(bulkEditable([property('text'), property('gallery'), property('item')]).map(({ id }) => id)).toEqual([
        'text',
    ]);
});
