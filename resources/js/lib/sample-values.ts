import { linksText } from '@/lib/entity-links';
import { fieldChoices } from '@/lib/entity-fields';
import type { TitleValues } from '@/lib/item-header';
import { showText } from '@/lib/property-rules';
import type { EntityType, ItemValue, LinkValue, LinkValueKind, PropertyKind, PropertyRules } from '@/types';

/** The example values of a preview, by kind of property. */
export type Examples = Record<PropertyKind, (string | boolean)[]>;

/**
 * The examples of an item, for the previews of the header and of the card layout, from the demo data's Dune
 * (`database/seeders/mod.rs`): a title, an author, a publisher, a year, a summary and Read set to Yes.
 */
export const itemExamples: Examples = {
    text: ['Dune', 'Frank Herbert', 'Chilton Books', 'Arrakis', 'Paul Atreides', 'Chani'],
    long_text: [
        'On the desert planet Arrakis, young Paul Atreides is drawn into a war over the spice.\n\nThe first novel of the Dune saga.',
    ],
    number: ['1965', '3', '412', '12', '7', '24'],
    boolean: [true],
    entity: ['Frank Herbert', 'Chilton Books'],
};

/** The examples of an entity: Dune's author, with the properties of the demo data's Authors first. */
export const entityExamples: Examples = {
    text: ['Frank Herbert', 'American', 'Tacoma', 'Science fiction', 'Chilton Books', 'Dune'],
    long_text: ['American science fiction writer, best known for Dune and its sequels.'],
    number: ['1920', '1986', '6', '23', '3', '12'],
    boolean: [true],
    // Entity types have no such property.
    entity: [],
};

/** The examples of Dune's publisher, with the properties of the demo data's Publishers first. */
const publisherExamples: Examples = {
    text: ['Chilton Books', 'Philadelphia', 'United States', 'Science fiction', 'Frank Herbert', 'Dune'],
    long_text: ['American publisher, the first to publish Dune.'],
    number: ['1904', '1965', '3', '12', '7', '24'],
    boolean: [true],
    entity: [],
};

/** What the entities of `itemExamples` are, by their names. */
const linkedExamples = new Map<unknown, Examples>([
    [itemExamples.entity[0], entityExamples],
    [itemExamples.entity[1], publisherExamples],
]);

/** The example of a text with a format, whichever it is: the digits of an ISBN are those of its barcode. */
const formatExample = '9782070368228';

/**
 * Fixed example values, by property key: the nth property of a kind gets the nth example of that kind, and a text with
 * a format an example of it.
 */
export function sampleValues(
    properties: { key: string; kind: PropertyKind; rules?: PropertyRules | null }[],
    samples: Examples,
): Record<string, string | boolean> {
    const counts: Partial<Record<PropertyKind, number>> = {};
    const values: Record<string, string | boolean> = {};

    for (const property of properties) {
        if (property.rules?.format) {
            values[property.key] = showText(property.rules.format, formatExample);
            continue;
        }
        const examples = samples[property.kind];
        const position = counts[property.kind] ?? 0;
        counts[property.kind] = position + 1;
        values[property.key] = examples[position % examples.length];
    }

    return values;
}

/** The example values with those of each entity too, as a title and a subtitle show them. */
export function withEntityValues(
    properties: { key: string; kind: PropertyKind; entity_type_id?: string | null }[],
    samples: Record<string, string | boolean>,
    entityTypes: Pick<EntityType, 'id' | 'properties'>[] = [],
): TitleValues {
    const choices = fieldChoices(entityTypes);
    const entities = properties
        .filter(({ kind }) => kind === 'entity')
        .map((property) => {
            const name = String(samples[property.key]);
            const fields = choices(property).map((field) => ({ ...field, key: field.id }));

            return [property.key, [{ name, values: sampleValues(fields, linkedExamples.get(name) ?? entityExamples) }]];
        });

    return { ...samples, ...Object.fromEntries(entities) };
}

/** What is associated with an entity, from the demo data's film Dune: the character of an actor, for one. */
const linkValueExamples: Record<LinkValueKind, ItemValue> = {
    text: 'Paul Atreides',
    number: 1,
    boolean: true,
    entity: 'Paul Atreides',
};

/** The example values, each entity followed by one associated with it, in parentheses, as on a card. */
export function withLinkValues(
    properties: { key: string; link_value?: LinkValue | null }[],
    samples: Record<string, string | boolean>,
): Record<string, string | boolean> {
    const values = { ...samples };
    for (const { key, link_value: linkValue } of properties) {
        if (!linkValue) continue;
        const link = {
            entity: String(values[key]),
            value: linkValue.rules?.format ? formatExample : linkValueExamples[linkValue.kind],
        };
        // The examples are names already, not ids.
        values[key] = linksText([link], null, (name) => name, linkValue);
    }

    return values;
}
