import type { PropertyKind } from '@/types';

/**
 * The example values of the previews, for the header and for the card layout, from the demo data's Dune
 * (`database/seeders/mod.rs`): a title, an author, a publisher, a year, a summary and Read set to Yes.
 */
const samples: Record<PropertyKind, (string | boolean)[]> = {
    text: ['Dune', 'Frank Herbert', 'Chilton Books', 'Arrakis', 'Paul Atreides', 'Chani'],
    long_text: [
        'On the desert planet Arrakis, young Paul Atreides is drawn into a war over the spice.\n\nThe first novel of the Dune saga.',
    ],
    number: ['1965', '3', '412', '12', '7', '24'],
    boolean: [true],
};

/** Fixed example values, by property key: the nth property of a kind gets the nth example of that kind. */
export function sampleValues(properties: { key: string; kind: PropertyKind }[]): Record<string, string | boolean> {
    const counts: Partial<Record<PropertyKind, number>> = {};
    const values: Record<string, string | boolean> = {};

    for (const property of properties) {
        const examples = samples[property.kind];
        const position = counts[property.kind] ?? 0;
        counts[property.kind] = position + 1;
        values[property.key] = examples[position % examples.length];
    }

    return values;
}
