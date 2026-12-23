import { describe, expect, it } from 'vite-plus/test';

import { fieldChoices, fieldsLeavingItemTypes } from '@/lib/entity-fields';
import type { Property, PropertyKind } from '@/types';

const property = (id: string, kind: PropertyKind = 'text'): Property => ({
    id,
    label: id,
    slug: id,
    kind,
    required: false,
});

const authors = {
    id: 'authors',
    properties: [
        property('name'),
        property('biography', 'long_text'),
        property('born', 'number'),
        property('alive', 'boolean'),
        property('website', 'url'),
        property('publisher', 'entity'),
    ],
};

describe('fieldChoices', () => {
    const choices = fieldChoices([authors]);

    it('lists the texts and numbers of the entity type, and no link to other entities', () => {
        expect(choices({ kind: 'entity', entity_type_id: 'authors' }).map(({ id }) => id)).toEqual(['name', 'born']);
    });

    it('has none for another entity type, nor once the property links to nothing', () => {
        expect(choices({ kind: 'entity', entity_type_id: 'publishers' })).toEqual([]);
        expect(choices({ kind: 'text', entity_type_id: 'authors' })).toEqual([]);
    });
});

describe('fieldsLeavingItemTypes', () => {
    const saved = [property('name'), property('born', 'number'), property('city')];
    const draft = (id: string, kind?: PropertyKind) => ({ ...property(id, kind), key: id });
    const shown = { name: ['Books'], born: ['Books', 'Comics'] };

    it('finds the properties deleted, or whose kind no longer fits, that an item type shows', () => {
        const leaving = fieldsLeavingItemTypes(saved, [draft('name', 'long_text')], shown);

        expect(leaving.map(({ id }) => id)).toEqual(['name', 'born']);
    });

    it('leaves out those that still fit', () => {
        expect(fieldsLeavingItemTypes(saved, [draft('name', 'number'), draft('born')], shown)).toEqual([]);
    });
});
