import { describe, expect, it } from 'vite-plus/test';

import { chosenTypes } from '@/components/types/item-types-field';
import { translator } from '@/lib/i18n';
import { plainText } from '@/lib/item-header';
import { cardAreas } from '@/lib/item-layout';
import {
    itemSegments,
    labelsById,
    linksOnlyTo,
    losingLinks,
    propertyOf,
    typesLeftOut,
    typesLinkingOnlyTo,
    withSides,
} from '@/lib/item-links';
import { draftErrors, draftOf, valuesOf } from '@/lib/item-values';
import { withCardValues } from '@/lib/sample-values';
import type { Property } from '@/types';

const t = translator('en');

const sequel: Property = {
    id: 'sequel',
    label: 'Sequel to',
    slug: 'sequel-to',
    kind: 'item',
    required: false,
    multiple: true,
    linked_item_types: ['books', 'films'],
    two_way: true,
    other_label: 'Prequel to',
};
const editions: Property = { ...sequel, id: 'editions', label: 'Other editions', other_label: null };

describe('the two sides of a two-way property', () => {
    it('are two fields, one after the other, unless they have the same label', () => {
        expect(withSides([sequel, editions]).map(({ id, label }) => [id, label])).toEqual([
            ['sequel', 'Sequel to'],
            ['sequel.other', 'Prequel to'],
            ['editions', 'Other editions'],
        ]);
        expect(labelsById([sequel]).get('sequel.other')).toBe('Prequel to');
        expect(propertyOf('sequel.other')).toBe('sequel');
    });

    it('are edited and sent apart', () => {
        const draft = draftOf([sequel], { sequel: ['dune'], 'sequel.other': ['children'] });

        expect(draft['sequel.other']).toEqual([{ key: '0', entity: 'children', value: null }]);
        expect(valuesOf([sequel], draft)).toEqual({ sequel: ['dune'], 'sequel.other': ['children'] });
        expect(valuesOf([sequel], draftOf([sequel], {}))).toEqual({ sequel: null, 'sequel.other': null });
    });

    it('stay together on a card, without the one that has no link', () => {
        const areas = { left: ['sequel', 'year'], right: [], wide: [] };
        const link = [{ text: 'Dune', secondary: false }];

        expect(cardAreas(areas, { year: 1969, sequel: link, 'sequel.other': link }).left).toEqual([
            'sequel',
            'sequel.other',
            'year',
        ]);
        expect(cardAreas(areas, { 'sequel.other': link }).left).toEqual(['sequel.other']);
    });

    it('both have an example in the preview, of the type described', () => {
        const example = withCardValues([{ ...sequel, key: 'sequel' }], {}, { ranges: {}, locale: 'en' }, {}, 'Book');

        expect(example['sequel.other']).toEqual([
            { text: 'Children of Dune', secondary: false },
            { text: ' ·\u00a0Book', secondary: true },
        ]);
    });
});

describe('a link to a single item', () => {
    const edition: Property = { ...editions, id: 'edition', multiple: false, two_way: false, required: true };

    it('is its id, which a required property needs', () => {
        const draft = draftOf([edition], { edition: ['dune'] });

        expect(draft).toEqual({ edition: 'dune' });
        expect(valuesOf([edition], draft)).toEqual({ edition: ['dune'] });
        expect(draftErrors([edition], { edition: null }, () => false)).toEqual({
            'values.edition': 'errors.required',
        });
    });
});

describe('itemSegments', () => {
    const items = { dune: { title: 'Dune', singular: 'Book' }, untitled: { title: null, singular: 'Film' } };
    const itemOf = (id: string) => items[id as keyof typeof items];

    it('links each title to its item, with its type when the property names several', () => {
        const shown = itemSegments(['dune', 'untitled'], sequel, itemOf, t);

        expect(plainText(shown)).toBe('Dune ·\u00a0Book, Untitled film ·\u00a0Film');
        expect(shown.filter(({ item }) => item).map(({ text, item }) => [text, item])).toEqual([
            ['Dune', 'dune'],
            ['Untitled film', 'untitled'],
        ]);
        expect(plainText(itemSegments(['dune'], { linked_item_types: 'all' }, itemOf, t))).toBe('Dune ·\u00a0Book');
        expect(plainText(itemSegments(['dune'], { linked_item_types: ['books'] }, itemOf, t))).toBe('Dune');
    });
});

it('counts once the items that lose a link, without those that are deleted too', () => {
    expect(
        losingLinks([
            { id: 'dune', linked_by: ['messiah', 'children'] },
            { id: 'messiah', linked_by: ['dune', 'children'] },
        ]),
    ).toBe(1);
    expect(losingLinks([{ id: 'dune' }])).toBe(0);
});

describe('the item types of a property', () => {
    it('are all of them or some, one replacing the other', () => {
        expect(chosenTypes(['books', 'all'], ['books'])).toBe('all');
        expect(chosenTypes(['all', 'films'], 'all')).toEqual(['films']);
        expect(chosenTypes([], 'all')).toEqual([]);
        expect(chosenTypes(['books', 'films'], ['books'])).toEqual(['books', 'films']);
    });

    it('can’t lose those that items are linked to', () => {
        expect(typesLeftOut(['books', 'films'], ['books'], ['books', 'films'])).toEqual(['films']);
        expect(typesLeftOut('all', ['books'], ['records'])).toEqual(['records']);
        expect(typesLeftOut(['books'], 'all', ['books'])).toEqual([]);
        // The other side of a two-way link can be of a type that it never named.
        expect(typesLeftOut(['films'], ['films'], ['books'])).toEqual([]);
    });

    it('can’t be deleted when it’s the only one of another type’s property', () => {
        const types = [
            { id: 'books', properties: [{ linked_item_types: ['films'] }] },
            { id: 'films', properties: [{ linked_item_types: ['films'] }, { linked_item_types: 'all' as const }] },
        ];

        expect(typesLinkingOnlyTo(types, 'films').map(({ id }) => id)).toEqual(['books']);
        expect(typesLinkingOnlyTo(types, 'books')).toEqual([]);
        expect(linksOnlyTo({ linked_item_types: 'all' }, 'books')).toBe(false);
    });
});
