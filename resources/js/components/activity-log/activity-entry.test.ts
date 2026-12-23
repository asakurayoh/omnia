import { describe, expect, it } from 'vite-plus/test';

import { details } from '@/components/activity-log/activity-entry';
import { translator } from '@/lib/i18n';
import type { ActivityEntry } from '@/types';

const t = translator('en');
const names = { itemTypes: new Map([['books', 'Books']]), entityTypes: new Map([['authors', 'Authors']]) };

const entry = (fields: Partial<ActivityEntry>): ActivityEntry => ({
    id: 1,
    log: 'items',
    event: 'updated',
    subject_type: 'item',
    changes: {},
    properties: {},
    causer_type: null,
    causer_id: null,
    created_at: '',
    ...fields,
});

describe('details', () => {
    it('names the entities of an item as they were, without the lists that did not change', () => {
        const changed = entry({
            changes: {
                old: { values: { publisher: ['chilton'] } },
                attributes: { values: { publisher: ['chilton'], author: ['terry', 'nobody'] } },
            },
            properties: {
                labels: { author: 'Author', publisher: 'Publisher' },
                entities: {
                    terry: { title: 'Terry Pratchett', singular: 'Author' },
                    nobody: { title: null, singular: 'Author' },
                },
            },
        });

        expect(details(changed, t, names)).toEqual(['Author: — → Terry Pratchett, Untitled author']);
    });

    it('shows the values associated with entities as a card does', () => {
        const changed = entry({
            changes: {
                old: { values: { actors: [{ entity: 'keanu' }] } },
                attributes: { values: { actors: [{ entity: 'keanu', value: 'neo' }] } },
            },
            properties: {
                labels: { actors: 'Actors' },
                link_values: { actors: { label: 'Role', kind: 'entity' } },
                entities: {
                    keanu: { title: 'Keanu Reeves', singular: 'Actor' },
                    neo: { title: 'Neo', singular: 'Character' },
                },
            },
        });

        expect(details(changed, t, names)).toEqual(['Actors: Keanu Reeves → Keanu Reeves (Neo)']);
    });

    it('says which value a property associates with each entity, and how many items lost theirs', () => {
        const role = { label: 'Role', kind: 'entity', entity_type_id: 'authors', required: true };
        const property = (fields: Partial<ActivityEntry>) =>
            entry({ log: 'item_types', subject_type: 'item_type_property', ...fields });

        expect(
            details(
                property({
                    changes: { old: { link_value: role }, attributes: { link_value: null } },
                    properties: { name: 'Actors', values_deleted: 12 },
                }),
                t,
                names,
            ),
        ).toEqual(['Value of each entity: Role (Entity: Authors, Required) → —', 'Values deleted in 12 items']);
        expect(
            details(
                property({
                    event: 'created',
                    changes: {
                        attributes: {
                            kind: 'entity',
                            entity_type_id: 'authors',
                            multiple: true,
                            link_value: { label: 'Rank', kind: 'number', entity_type_id: null, required: false },
                        },
                    },
                }),
                t,
                names,
            ),
        ).toEqual(['Entity type: Authors', 'Several values: Yes', 'Value of each entity: Rank (Number)']);
    });

    it('says what happened to the image of an item or an entity, whether or not its values changed', () => {
        expect(details(entry({ properties: { image: 'replaced' } }), t, names)).toEqual(['Image: replaced']);
        expect(details(entry({ event: 'created', properties: { image: 'added' } }), t, names)).toEqual([
            'Image: added',
        ]);
    });

    it('says whether an entity type allows an image, and how many were deleted', () => {
        const turnedOff = (images: number) =>
            entry({
                log: 'entity_types',
                subject_type: 'entity_type',
                changes: { old: { allows_image: true }, attributes: { allows_image: false } },
                properties: { name: 'Authors', images },
            });

        expect(details(turnedOff(4), t, names)).toEqual(['Allow an image: Yes → No', '4 images deleted']);
        expect(details(turnedOff(1), t, names)).toEqual(['Allow an image: Yes → No', '1 image deleted']);
    });

    it('gives the entity type and Several values of a property that links to entities', () => {
        const property = (fields: Partial<ActivityEntry>) =>
            entry({
                log: 'item_types',
                subject_type: 'item_type_property',
                properties: { item_type_id: 'books' },
                ...fields,
            });
        const attributes = { kind: 'entity', entity_type_id: 'authors', multiple: true };

        expect(details(property({ event: 'created', changes: { attributes } }), t, names)).toEqual([
            'Entity type: Authors',
            'Several values: Yes',
            'Item type: Books',
        ]);
        expect(
            details(
                property({
                    changes: { old: { entity_type_id: 'gone' }, attributes: { entity_type_id: 'authors' } },
                }),
                t,
                names,
            ),
        ).toEqual(['Entity type: a deleted type → Authors', 'Item type: Books']);
    });

    it('gives them for a property of an entity type too, apart from the type it belongs to', () => {
        const property = (fields: Partial<ActivityEntry>) =>
            entry({ log: 'entity_types', subject_type: 'entity_type_property', ...fields });
        const attributes = { kind: 'entity', linked_entity_type_id: 'authors', multiple: false };

        expect(details(property({ event: 'created', changes: { attributes } }), t, names)).toEqual([
            'Entity type: Authors',
            'Several values: No',
        ]);
        expect(details(property({ properties: { values_deleted: 2 } }), t, names)).toEqual([
            'Values deleted in 2 entities',
        ]);
    });

    it('shows a web address after its text, neither being a link', () => {
        const changed = entry({
            changes: {
                old: { values: { site: { url: 'https://example.com' } } },
                attributes: { values: { site: { url: 'https://example.com', text: 'Publisher' } } },
            },
            properties: { labels: { site: 'Website' } },
        });

        expect(details(changed, t, names)).toEqual(['Website: https://example.com → Publisher (https://example.com)']);
    });

    it('shows the rules of a property, and those of the value of each entity', () => {
        const changed = entry({
            log: 'item_types',
            subject_type: 'item_type_property',
            changes: {
                old: { rules: null, link_value: { label: 'Copies', kind: 'number' } },
                attributes: {
                    rules: { format: 'isbn' },
                    link_value: { label: 'Copies', kind: 'number', rules: { min: 1, max: 9 }, required: true },
                },
            },
        });

        expect(details(changed, t, names)).toEqual([
            'Rules: — → ISBN',
            'Value of each entity: Copies (Number) → Copies (Number, Minimum: 1, Maximum: 9, Required)',
        ]);
    });

    it('says that a property became shared, without the id of the shared one', () => {
        const changed = entry({
            log: 'item_types',
            subject_type: 'item_type_property',
            changes: { old: { shared_property_id: null }, attributes: { shared_property_id: 'shared-year' } },
            properties: { name: 'Year', item_type_id: 'books' },
        });

        expect(details(changed, t, names)).toEqual(['Shared: No → Yes', 'Item type: Books']);
    });

    it('names the types that got their own property once it is no longer shared', () => {
        const unshared = entry({
            log: 'item_types',
            event: 'unshared',
            subject_type: 'shared_property',
            properties: { name: 'Year', item_types: ['Books', 'Films'] },
        });

        expect(details(unshared, t, names)).toEqual(['Item types: Books, Films']);
    });

    it('only names the type that starts using a shared property', () => {
        const added = entry({
            log: 'item_types',
            event: 'shared_property_added',
            subject_type: 'item_type',
            changes: { attributes: { shared_property_id: 'shared-year', label: 'Year', kind: 'number' } },
            properties: { name: 'Year', item_type_id: 'books' },
        });

        expect(details(added, t, names)).toEqual(['Item type: Books']);
    });
});
