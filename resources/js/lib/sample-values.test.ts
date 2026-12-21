import { describe, expect, it } from 'vite-plus/test';

import { sampleValues } from '@/lib/sample-values';
import type { PropertyKind } from '@/types';

const property = (key: string, kind: PropertyKind) => ({ key, kind });

describe('sampleValues', () => {
    it('gives Dune’s values, from the demo data, to the properties of each kind in turn', () => {
        expect(
            sampleValues([
                property('title', 'text'),
                property('author', 'text'),
                property('year', 'number'),
                property('publisher', 'text'),
                property('summary', 'long_text'),
                property('read', 'boolean'),
            ]),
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

    it('starts over once a kind runs out of examples', () => {
        expect(sampleValues([property('read', 'boolean'), property('signed', 'boolean')])).toEqual({
            read: true,
            signed: true,
        });
    });
});
