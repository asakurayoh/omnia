import { describe, expect, it } from 'vite-plus/test';

import { comparedProperties, usersOf } from '@/components/entities/merge-comparison';
import { translator } from '@/lib/i18n';
import type { EntityType, HeaderEntry, Property } from '@/types';

const property = (id: string): Property => ({
    id,
    label: id,
    slug: id,
    kind: 'text',
    required: false,
    entity_type_id: null,
    multiple: false,
});

const entry = (id: string): HeaderEntry => ({ property: id, prefix: '', suffix: '', secondary: false, fields: [] });

const authors = (...titles: string[][]): EntityType => ({
    id: 'authors',
    singular: 'Author',
    plural: 'Authors',
    gender: 'masculine',
    slug: 'authors',
    properties: ['name', 'nationality', 'born', 'biography'].map(property),
    header: {
        subtitle_position: 'below',
        templates: titles.map((title) => ({ title: title.map(entry), subtitle: [entry('nationality')] })),
    },
    sort_title: [],
    layout: null,
    allows_image: false,
    has_page: false,
    validation: [],
});

describe('comparedProperties', () => {
    const values = [
        { name: 'J.R.R. Tolkien', nationality: 'British' },
        { name: 'Tolkien', born: 1892 },
    ];
    const compared = (type: EntityType) => comparedProperties(type, values).map(({ id }) => id);

    it('has the values of either one, in the order of the type, without the name in the title', () => {
        expect(compared(authors(['name'], ['name']))).toEqual(['nationality', 'born']);
    });

    it('keeps a name that a title shows with something else, or not always', () => {
        expect(compared(authors(['name', 'born']))).toEqual(['name', 'nationality', 'born']);
        expect(compared(authors(['name'], ['born']))).toEqual(['name', 'nationality', 'born']);
        expect(compared(authors())).toEqual(['name', 'nationality', 'born']);
    });
});

describe('usersOf', () => {
    const types = [
        { id: 'countries', singular: 'Country', plural: 'Countries' },
        { id: 'publishers', singular: 'Publisher', plural: 'Publishers' },
    ];
    const comparison = {
        itemCounts: { both: 2, items: 1 },
        entityCounts: { both: { publishers: 1, countries: 3 }, entities: { publishers: 1 } },
    };
    const users = (entity: string) => usersOf(entity, comparison, types, translator('en'));

    it('lists the items, then the entities in the order of their types', () => {
        expect(users('both')).toMatchObject({ text: '2 items, 3 countries and 1 publisher', count: 6 });
        expect(users('items')).toMatchObject({ text: '1 item', count: 1 });
        expect(users('entities')).toMatchObject({ text: '1 publisher', count: 1 });
        expect(users('none')).toEqual({ text: '', subject: '', count: 0 });
    });

    it('says in a sentence that the items are those of every collection', () => {
        expect(users('items').subject).toBe('1 item, in all collections,');
        expect(users('both').subject).toBe('3 countries, 1 publisher and 2 items, in all collections,');
    });
});
