import { describe, expect, it } from 'vite-plus/test';

import { entityExamples, itemExamples, sampleValues, withEntityValues, withLinkValues } from '@/lib/sample-values';
import type { PropertyKind } from '@/types';

const property = (key: string, kind: PropertyKind) => ({ key, kind });

describe('sampleValues', () => {
    it('gives Dune’s values, from the demo data, to the properties of each kind in turn', () => {
        expect(
            sampleValues(
                [
                    property('title', 'text'),
                    property('author', 'entity'),
                    property('year', 'number'),
                    property('publisher', 'entity'),
                    property('summary', 'long_text'),
                    property('read', 'boolean'),
                ],
                itemExamples,
            ),
        ).toEqual({
            title: 'Dune',
            author: 'Frank Herbert',
            year: '1965',
            publisher: 'Chilton Books',
            summary:
                'On the desert planet Arrakis, young Paul Atreides is drawn into a war over the spice.\n\nThe first novel of the Dune saga.',
            read: true,
        });
    });

    it('gives a text with a format an example of it, and the next text the next example', () => {
        expect(
            sampleValues(
                [
                    { ...property('isbn', 'text'), rules: { format: 'isbn' } },
                    { ...property('ean', 'text'), rules: { format: 'barcode' } },
                    property('title', 'text'),
                ],
                itemExamples,
            ),
        ).toEqual({ isbn: '978-2-07-036822-8', ean: '9782070368228', title: 'Dune' });
    });

    it('starts over once a kind runs out of examples', () => {
        expect(sampleValues([property('read', 'boolean'), property('signed', 'boolean')], itemExamples)).toEqual({
            read: true,
            signed: true,
        });
    });

    it('describes Dune’s author to the properties of the demo Authors', () => {
        expect(
            sampleValues(
                [
                    property('name', 'text'),
                    property('nationality', 'text'),
                    property('birth-year', 'number'),
                    property('biography', 'long_text'),
                ],
                entityExamples,
            ),
        ).toEqual({
            name: 'Frank Herbert',
            nationality: 'American',
            'birth-year': '1920',
            biography: 'American science fiction writer, best known for Dune and its sequels.',
        });
    });
});

describe('withLinkValues', () => {
    it('adds an example after the entity of a property that associates a value, its label for a yes/no', () => {
        const linkValue = { label: 'Lead', entity_type_id: null, required: false };
        const samples = { title: 'Dune', actors: 'Frank Herbert', crew: 'Chilton Books' };

        expect(
            withLinkValues(
                [
                    { key: 'title' },
                    { key: 'actors', link_value: { ...linkValue, kind: 'text' } },
                    { key: 'crew', link_value: { ...linkValue, kind: 'boolean' } },
                ],
                samples,
            ),
        ).toEqual({ title: 'Dune', actors: 'Frank Herbert (Paul Atreides)', crew: 'Chilton Books (Lead)' });
    });
});

describe('withEntityValues', () => {
    it('gives each entity the values of what it is in the demo data, for the fields of its type', () => {
        const entityType = (id: string, ...fields: string[]) => ({
            id,
            properties: [
                ...fields.map((field) => ({
                    ...property(field, 'text'),
                    id: field,
                    label: field,
                    slug: field,
                    required: false,
                })),
                { ...property('biography', 'long_text'), id: 'biography', label: '', slug: '', required: false },
            ],
        });
        const properties = [
            property('title', 'text'),
            { ...property('author', 'entity'), entity_type_id: 'authors' },
            { ...property('publisher', 'entity'), entity_type_id: 'publishers' },
        ];

        expect(
            withEntityValues(properties, sampleValues(properties, itemExamples), [
                entityType('authors', 'name', 'nationality'),
                entityType('publishers', 'company', 'city'),
            ]),
        ).toEqual({
            title: 'Dune',
            author: [{ name: 'Frank Herbert', values: { name: 'Frank Herbert', nationality: 'American' } }],
            publisher: [{ name: 'Chilton Books', values: { company: 'Chilton Books', city: 'Philadelphia' } }],
        });
    });
});
