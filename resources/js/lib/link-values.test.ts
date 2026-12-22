import { describe, expect, it } from 'vite-plus/test';

import { lostValues, refusedCounts } from '@/lib/link-values';
import type { LinkValue, Property, PropertyDraft } from '@/types';

const role: LinkValue = { label: 'Role', kind: 'entity', entity_type_id: 'characters', required: false };

const actors: Property = {
    id: 'actors',
    label: 'Actors',
    slug: 'actors',
    kind: 'entity',
    required: false,
    entity_type_id: 'people',
    multiple: true,
    link_value: role,
};

describe('lostValues', () => {
    const lost = (changes: Partial<PropertyDraft>, count = 12) =>
        lostValues([actors], [{ ...actors, key: 'actors', ...changes }], { actors: count }).map(({ count }) => count);

    it('finds the values that no longer fit: without one, of another kind, or of another entity type', () => {
        expect(lost({ link_value: null })).toEqual([12]);
        expect(lost({ multiple: false, link_value: null })).toEqual([12]);
        expect(lost({ link_value: { ...role, kind: 'text', entity_type_id: null } })).toEqual([12]);
        expect(lost({ link_value: { ...role, entity_type_id: 'planets' } })).toEqual([12]);
    });

    it('keeps them under another label, or once required', () => {
        expect(lost({ link_value: { ...role, label: 'Character', required: true } })).toEqual([]);
    });

    it('finds nothing without any item, nor for a property that associated no value', () => {
        expect(lost({ link_value: null }, 0)).toEqual([]);
        expect(lostValues([{ ...actors, link_value: null }], [{ ...actors, key: 'actors' }], { actors: 12 })).toEqual(
            [],
        );
    });
});

describe('refusedCounts', () => {
    it('reads the server’s numbers, by property', () => {
        expect(refusedCounts({ 'link_values.actors': '3', 'properties.0.label': 'errors.required' })).toEqual({
            actors: 3,
        });
    });
});
