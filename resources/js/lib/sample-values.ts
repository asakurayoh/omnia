import { linkSegments } from '@/lib/entity-links';
import { fieldChoices } from '@/lib/entity-fields';
import type { CardValues, ShownEntity, TitleValues } from '@/lib/item-header';
import type { CardFields } from '@/lib/item-layout';
import type { IsbnRanges } from '@/lib/isbn';
import { showText } from '@/lib/property-rules';
import type { EntityType, ItemValue, LinkValue, LinkValueKind, PropertyKind, PropertyRules, WebAddress } from '@/types';

/** The example values of a preview, by kind of property. */
export type Examples = Record<PropertyKind, (string | boolean | WebAddress)[]>;

/**
 * The examples of an item, for the previews of the header and of the card layout, from the demo data's Dune
 * (`database/seeders/mod.rs`): a title, an author, a publisher, a year, a summary, a page and Read set to Yes.
 */
export const itemExamples: Examples = {
    text: ['Dune', 'Frank Herbert', 'Chilton Books', 'Arrakis', 'Paul Atreides', 'Chani'],
    long_text: [
        'On the desert planet Arrakis, young Paul Atreides is drawn into a war over the spice.\n\nThe first novel of the Dune saga.',
    ],
    number: ['1965', '3', '412', '12', '7', '24'],
    boolean: [true],
    url: [
        { url: 'https://www.example.com/dune' },
        { url: 'https://www.example.com/chilton-books', text: 'Publisher’s page' },
    ],
    entity: ['Frank Herbert', 'Chilton Books'],
};

/** The examples of an entity: Dune's author, with the properties of the demo data's Authors first. */
export const entityExamples: Examples = {
    text: ['Frank Herbert', 'American', 'Tacoma', 'Science fiction', 'Chilton Books', 'Dune'],
    long_text: ['American science fiction writer, best known for Dune and its sequels.'],
    number: ['1920', '1986', '6', '23', '3', '12'],
    boolean: [true],
    url: [{ url: 'https://www.example.com/frank-herbert' }],
    entity: ['United States', 'Chilton Books'],
};

/** The examples of a country, with the properties of the demo data's Countries first. */
const countryExamples: Examples = {
    text: ['United States', 'North America', 'Washington', 'English', 'Dollar', 'US'],
    long_text: ['The country of Frank Herbert and of Chilton Books.'],
    number: ['1776', '50', '3', '12', '7', '24'],
    boolean: [true],
    url: [{ url: 'https://www.example.com/united-states' }],
    entity: ['United States'],
};

/** The examples of Dune's publisher, with the properties of the demo data's Publishers first. */
const publisherExamples: Examples = {
    text: ['Chilton Books', 'Philadelphia', 'United States', 'Science fiction', 'Frank Herbert', 'Dune'],
    long_text: ['American publisher, the first to publish Dune.'],
    number: ['1904', '1965', '3', '12', '7', '24'],
    boolean: [true],
    url: [{ url: 'https://www.example.com/chilton-books' }],
    entity: ['United States'],
};

/** What the entities of `itemExamples` and `entityExamples` are, by their names. */
const linkedExamples = new Map<unknown, Examples>([
    [itemExamples.entity[0], entityExamples],
    [itemExamples.entity[1], publisherExamples],
    [entityExamples.entity[0], countryExamples],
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
    ranges: IsbnRanges,
): Record<string, string | boolean | WebAddress> {
    const counts: Partial<Record<PropertyKind, number>> = {};
    const values: Record<string, string | boolean | WebAddress> = {};

    for (const property of properties) {
        if (property.rules?.format) {
            values[property.key] = showText(property.rules.format, formatExample, ranges);
            continue;
        }
        const examples = samples[property.kind];
        const position = counts[property.kind] ?? 0;
        counts[property.kind] = position + 1;
        values[property.key] = examples[position % examples.length];
    }

    return values;
}

/** The example values of `examples` with those of each entity too, as a title and a subtitle show them. */
export function sampleTitleValues(
    properties: { key: string; kind: PropertyKind; entity_type_id?: string | null; rules?: PropertyRules | null }[],
    examples: Examples,
    ranges: IsbnRanges,
    entityTypes: Pick<EntityType, 'id' | 'properties'>[] = [],
): TitleValues {
    const samples = sampleValues(properties, examples, ranges);
    const choices = fieldChoices(entityTypes);
    const entities = properties
        .filter(({ kind }) => kind === 'entity')
        .map((property) => {
            const example = samples[property.key];
            const name = typeof example === 'string' ? example : '';
            const fields = choices(property).map((field) => ({ ...field, key: field.id }));

            return [
                property.key,
                [{ name, values: sampleValues(fields, linkedExamples.get(name) ?? entityExamples, ranges) }],
            ];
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

/**
 * The example values as the rest of a card shows them: each entity by the `fields` of its property, or by its name,
 * then an example of what is associated with it, in parentheses. `titleValues` come from `sampleTitleValues`.
 */
export function withCardValues(
    properties: { key: string; kind: PropertyKind; link_value?: LinkValue | null }[],
    titleValues: TitleValues,
    ranges: IsbnRanges,
    fields: CardFields = {},
): CardValues {
    const entities = properties.flatMap(({ key, link_value: linkValue }) => {
        const shown = titleValues[key];
        if (!Array.isArray(shown)) return [];

        // The examples are names already, not ids.
        const entityOf = (id: string): ShownEntity => shown.find(({ name }) => name === id) ?? { name: id, values: {} };
        const value = linkValue && (linkValue.rules?.format ? formatExample : linkValueExamples[linkValue.kind]);
        const links = shown.map(({ name }) => ({ entity: name, ...(value ? { value } : {}) }));

        return [[key, linkSegments(links, null, entityOf, ranges, linkValue, fields[key])]];
    });

    return { ...titleValues, ...Object.fromEntries(entities) };
}
