import { describe, expect, it } from 'vite-plus/test';

import { fieldChoices } from '@/lib/entity-fields';
import {
    addableShared,
    draftOfShared,
    sharedPartOf,
    typesLosingDisplay,
    typesLosingRules,
    withShared,
} from '@/lib/shared-properties';
import type { Property, PropertyDraft, SharedProperty, TypeRule } from '@/types';

const year: SharedProperty = { id: 'shared-year', label: 'Year', slug: 'year', kind: 'number' };
const rating: SharedProperty = { id: 'shared-rating', label: 'Rating', slug: 'rating', kind: 'number' };
const own: Property = { ...year, id: 'books-year', required: true, shared_property_id: 'shared-year' };
const draft: PropertyDraft = { ...own, key: own.id };

describe('withShared', () => {
    it('gives a draft what is common as it is now, and leaves what is its own', () => {
        const [changed] = withShared([draft], [{ ...year, label: 'Released', rules: { min: 1450 } }]);

        expect(changed).toMatchObject({ id: 'books-year', label: 'Released', rules: { min: 1450 }, required: true });
    });

    it('leaves the properties that aren’t shared, even with the same label', () => {
        const alone = { ...draft, shared_property_id: null };

        expect(withShared([alone], [{ ...year, label: 'Released' }])).toEqual([alone]);
    });
});

describe('sharedPartOf', () => {
    it('says whether the property is filterable, as its kind usually is unless it says otherwise', () => {
        expect(sharedPartOf(year).filterable).toBe(true);
        expect(sharedPartOf({ ...year, kind: 'long_text' }).filterable).toBe(false);
        expect(sharedPartOf({ ...year, filterable: false }).filterable).toBe(false);
    });

    it('says whether the property is sortable, which it isn’t unless it says so', () => {
        expect(sharedPartOf(year).sortable).toBe(false);
        expect(sharedPartOf({ ...year, sortable: true }).sortable).toBe(true);
    });
});

describe('addableShared', () => {
    it('leaves out what the type uses already', () => {
        expect(addableShared([year, rating], [draft])).toEqual([rating]);
    });
});

describe('draftOfShared', () => {
    it('is a new property of the type', () => {
        const added = draftOfShared(rating, [own]);

        expect(added).toMatchObject({ label: 'Rating', required: false, shared_property_id: 'shared-rating' });
        expect(added.id).toBeUndefined();
    });

    it('brings back the property that the form took out', () => {
        expect(draftOfShared(year, [own])).toMatchObject({ id: 'books-year', key: 'books-year', required: true });
    });
});

describe('typesLosingDisplay', () => {
    const type = (plural: string, id: string, shown: boolean) => ({
        plural,
        properties: [{ ...own, id }],
        header: {
            subtitle_position: 'below' as const,
            templates: shown
                ? [{ title: [{ property: id, prefix: '', suffix: '', secondary: false, fields: [] }], subtitle: [] }]
                : [],
        },
        sort_title: null as string[][] | null,
        layout: null,
    });
    const types = [type('Books', 'books-year', true), type('Films', 'films-year', false)];
    const losing = (changes: Partial<SharedProperty>) =>
        typesLosingDisplay(types, year.id, sharedPartOf({ ...year, ...changes }), fieldChoices([])).map(
            ({ plural }) => plural,
        );

    it('finds the types whose header shows it, once its kind fits none', () => {
        expect(losing({ kind: 'long_text' })).toEqual(['Books']);
    });

    it('finds none for another label, or another kind that fits a header', () => {
        expect(losing({ label: 'Released' })).toEqual([]);
        expect(losing({ kind: 'text' })).toEqual([]);
    });

    it('finds the types whose sort title has it, once it links to several entities or its kind has no order', () => {
        const sorted = [{ ...types[1], sort_title: [['title'], ['films-year']] }];
        const lost = (changes: Partial<SharedProperty>) =>
            typesLosingDisplay(sorted, year.id, sharedPartOf({ ...year, ...changes }), fieldChoices([])).length;

        expect(lost({ kind: 'boolean' })).toBe(0);
        expect(lost({ kind: 'url' })).toBe(1);
        expect(lost({ kind: 'entity', entity_type_id: 'people', multiple: true })).toBe(1);
    });

    it('finds the types whose card shows fields of other entities', () => {
        const fields = { 'books-year': [{ property: 'country', prefix: '', suffix: '', secondary: false }] };
        const linking = sharedPartOf({ ...year, kind: 'entity', entity_type_id: 'people' });
        const card = [{ ...types[1], properties: [own], layout: { areas: { left: ['books-year'] }, fields } }];

        expect(typesLosingDisplay(card, year.id, linking, fieldChoices([])).length).toBe(1);
    });

    it('finds the types whose card has it in a column, once it is a gallery', () => {
        const gallery = sharedPartOf({ ...year, kind: 'gallery' });
        const losing = (areas: Record<string, string[]>) =>
            typesLosingDisplay([{ ...types[1], layout: { areas, fields: {} } }], year.id, gallery, fieldChoices([]));

        expect(losing({ left: ['films-year'], wide: [] }).length).toBe(1);
        expect(losing({ left: [], wide: ['films-year'] }).length).toBe(0);
    });
});

describe('typesLosingRules', () => {
    const type = (plural: string, validation: TypeRule[] | null) => ({
        plural,
        properties: [own, { ...own, id: 'pages', shared_property_id: null }],
        validation,
    });
    const types = [
        type('Books', [{ rule: 'in_order', properties: ['books-year', 'pages'] }]),
        type('Films', [{ rule: 'at_least_one', properties: ['books-year', 'pages'] }]),
        type('Records', null),
    ];
    const losing = (kind: SharedProperty['kind']) =>
        typesLosingRules(types, year.id, sharedPartOf({ ...year, kind })).map(({ plural }) => plural);

    it('finds the types with a rule that the new kind no longer fits', () => {
        expect(losing('number')).toEqual([]);
        expect(losing('text')).toEqual(['Books']);
        expect(losing('item')).toEqual(['Books', 'Films']);
    });
});
