import { describe, expect, it } from 'vite-plus/test';

import { fieldChoices, fieldsLeavingHeaders } from '@/lib/entity-fields';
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

describe('fieldsLeavingHeaders', () => {
    const saved = [property('name'), property('born', 'number'), property('city')];
    const draft = (id: string, kind?: PropertyKind) => ({ ...property(id, kind), key: id });
    const inHeaders = { name: ['Books'], born: ['Books', 'Comics'] };

    it('finds the properties deleted, or whose kind no longer fits, that a header shows', () => {
        const leaving = fieldsLeavingHeaders(saved, [draft('name', 'long_text')], inHeaders);

        expect(leaving.map(({ id }) => id)).toEqual(['name', 'born']);
    });

    it('leaves out those that still fit', () => {
        expect(fieldsLeavingHeaders(saved, [draft('name', 'number'), draft('born')], inHeaders)).toEqual([]);
    });
});
