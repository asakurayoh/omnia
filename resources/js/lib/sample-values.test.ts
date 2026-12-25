import { describe, expect, it } from 'vite-plus/test';

import { entityExamples, itemExamples, sampleTitleValues, sampleValues, withCardValues } from '@/lib/sample-values';
import { shippedFormats } from '@/lib/shipped-isbn-ranges';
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
                    property('website', 'url'),
                ],
                itemExamples,
                shippedFormats,
            ),
        ).toEqual({
            title: 'Dune',
            author: 'Frank Herbert',
            year: '1965',
            publisher: 'Chilton Books',
            summary:
                'On the desert planet Arrakis, young Paul Atreides is drawn into a war over the spice.\n\nThe first novel of the Dune saga.',
            read: true,
            website: { url: 'https://www.example.com/dune' },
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
                shippedFormats,
            ),
        ).toEqual({ isbn: '978-2-07-036822-8', ean: '9782070368228', title: 'Dune' });
    });

    it('gives a date the precision of its property', () => {
        expect(
            sampleValues(
                [property('first', 'date'), { ...property('bought', 'date'), rules: { precision: 'month' } }],
                itemExamples,
                { ...shippedFormats, locale: 'fr' },
            ),
        ).toEqual({ first: '1er août 1965', bought: 'mars 2024' });
    });

    it('starts over once a kind runs out of examples', () => {
        expect(
            sampleValues([property('read', 'boolean'), property('signed', 'boolean')], itemExamples, shippedFormats),
        ).toEqual({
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
                shippedFormats,
            ),
        ).toEqual({
            name: 'Frank Herbert',
            nationality: 'American',
            'birth-year': '1920',
            biography: 'American science fiction writer, best known for Dune and its sequels.',
        });
    });
});

describe('withCardValues', () => {
    it('adds an example after the entity of a property that associates a value, its label for a yes/no', () => {
        const linkValue = { label: 'Lead', entity_type_id: null, required: false };
        const titleValues = {
            title: 'Dune',
            actors: [{ name: 'Frank Herbert', values: {} }],
            crew: [{ name: 'Chilton Books', values: {} }],
        };

        expect(
            withCardValues(
                [
                    property('title', 'text'),
                    { ...property('actors', 'entity'), link_value: { ...linkValue, kind: 'text' } },
                    { ...property('crew', 'entity'), link_value: { ...linkValue, kind: 'boolean' } },
                ],
                titleValues,
                shippedFormats,
            ),
        ).toEqual({
            title: 'Dune',
            actors: [{ text: 'Frank Herbert (Paul Atreides)', secondary: false }],
            crew: [{ text: 'Chilton Books (Lead)', secondary: false }],
        });
    });

    it('shows an entity by the fields of its property', () => {
        const publisher = { name: 'Chilton Books', values: { company: 'Chilton Books', city: 'Philadelphia' } };
        const field = { prefix: '', suffix: '', secondary: false };

        expect(
            withCardValues([property('publisher', 'entity')], { publisher: [publisher] }, shippedFormats, {
                publisher: [
                    { ...field, property: 'company' },
                    { ...field, property: 'city', prefix: '· ', secondary: true },
                ],
            }),
        ).toEqual({
            publisher: [
                { text: 'Chilton Books ', secondary: false },
                { text: '· Philadelphia', secondary: true },
            ],
        });
    });
});

describe('sampleTitleValues', () => {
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
            sampleTitleValues(properties, itemExamples, shippedFormats, [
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
