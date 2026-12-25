import type { ShownGallery } from '@/lib/galleries';
import { linkSegments } from '@/lib/entity-links';
import { fieldChoices } from '@/lib/entity-fields';
import { showsItemTypes, sidesOf, typeSuffix } from '@/lib/item-links';
import type { CardValues, Segment, ShownEntity, TitleValues } from '@/lib/item-header';
import type { CardFields, LayoutProperty } from '@/lib/item-layout';
import { cutDate } from '@/lib/dates';
import { type Formats, formatValue } from '@/lib/formats';
import type { EntityType, ItemValue, LinkValue, LinkValueKind, PropertyKind, PropertyRules, WebAddress } from '@/types';

/**
 * The example values of a preview, by kind of property. A gallery has the same everywhere, `galleryExample`, and so do
 * the links to items, `linkedItemExamples`.
 */
export type Examples = Record<Exclude<PropertyKind, 'gallery' | 'item'>, (string | boolean | WebAddress)[]>;

/** Six images of various proportions, as grey tiles like the image of an item: enough for the one that counts the others. */
const galleryExample: ShownGallery = {
    images: [3 / 4, 4 / 3, 1, 3 / 4, 4 / 3, 1].map((ratio) => ({ src: '', width: ratio * 1000, height: 1000 })),
};

/** What Dune links to, on each side of a property, from the demo data. */
const linkedItemExamples = ['Dune Messiah', 'Children of Dune'];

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
    date: ['1965-08-01', '2024-03-15', '2025-06-21'],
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
    date: ['1920-10-08', '1986-02-11', '1965-08-01'],
    url: [{ url: 'https://www.example.com/frank-herbert' }],
    entity: ['United States', 'Chilton Books'],
};

/** The examples of a country, with the properties of the demo data's Countries first. */
const countryExamples: Examples = {
    text: ['United States', 'North America', 'Washington', 'English', 'Dollar', 'US'],
    long_text: ['The country of Frank Herbert and of Chilton Books.'],
    number: ['1776', '50', '3', '12', '7', '24'],
    boolean: [true],
    date: ['1776-07-04', '1959-08-21', '1789-04-30'],
    url: [{ url: 'https://www.example.com/united-states' }],
    entity: ['United States'],
};

/** The examples of Dune's publisher, with the properties of the demo data's Publishers first. */
const publisherExamples: Examples = {
    text: ['Chilton Books', 'Philadelphia', 'United States', 'Science fiction', 'Frank Herbert', 'Dune'],
    long_text: ['American publisher, the first to publish Dune.'],
    number: ['1904', '1965', '3', '12', '7', '24'],
    boolean: [true],
    date: ['1965-08-01'],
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
 * a format an example of it. A date is as precise as its property asks. A gallery and links to items have none: no
 * title shows them.
 */
export function sampleValues(
    properties: { key: string; kind: PropertyKind; rules?: PropertyRules | null }[],
    samples: Examples,
    formats: Formats,
): Record<string, string | boolean | WebAddress> {
    const counts: Partial<Record<PropertyKind, number>> = {};
    const values: Record<string, string | boolean | WebAddress> = {};

    for (const property of properties) {
        if (property.kind === 'gallery' || property.kind === 'item') continue;
        if (property.rules?.format) {
            values[property.key] = formatValue(property, formatExample, formats);
            continue;
        }
        const examples = samples[property.kind];
        const position = counts[property.kind] ?? 0;
        counts[property.kind] = position + 1;
        const example = examples[position % examples.length];
        values[property.key] =
            property.kind === 'date' && typeof example === 'string'
                ? formatValue(property, cutDate(example, property.rules), formats)
                : example;
    }

    return values;
}

/** The example values of `examples` with those of each entity too, as a title and a subtitle show them. */
export function sampleTitleValues(
    properties: { key: string; kind: PropertyKind; entity_type_id?: string | null; rules?: PropertyRules | null }[],
    examples: Examples,
    formats: Formats,
    entityTypes: Pick<EntityType, 'id' | 'properties'>[] = [],
): TitleValues {
    const samples = sampleValues(properties, examples, formats);
    const choices = fieldChoices(entityTypes);
    const entities = properties
        .filter(({ kind }) => kind === 'entity')
        .map((property) => {
            const example = samples[property.key];
            const name = typeof example === 'string' ? example : '';
            const fields = choices(property).map((field) => ({ ...field, key: field.id }));

            return [
                property.key,
                [{ name, values: sampleValues(fields, linkedExamples.get(name) ?? entityExamples, formats) }],
            ];
        });

    return { ...samples, ...Object.fromEntries(entities) };
}

/** What is associated with an entity, from the demo data's film Dune: the character of an actor, for one. */
const linkValueExamples: Record<LinkValueKind, ItemValue> = {
    text: 'Paul Atreides',
    number: 1,
    boolean: true,
    date: '1965-08-01',
    entity: 'Paul Atreides',
};

function linkValueExample({ kind, rules }: LinkValue): ItemValue {
    const example = linkValueExamples[kind];
    if (kind === 'date') return cutDate(String(example), rules);

    return rules?.format ? formatExample : example;
}

/**
 * The example values as the rest of a card shows them: each entity by the `fields` of its property, or by its name,
 * then an example of what is associated with it, in parentheses. `titleValues` come from `sampleTitleValues`. A linked
 * item is of the type `singular`, when its property can link to several.
 */
export function withCardValues(
    properties: Pick<LayoutProperty, 'key' | 'kind' | 'link_value' | 'linked_item_types' | 'other_label'>[],
    titleValues: TitleValues,
    formats: Formats,
    fields: CardFields = {},
    singular = '',
): CardValues {
    const entities = properties.flatMap(({ key, link_value: linkValue }) => {
        const shown = titleValues[key];
        if (!Array.isArray(shown)) return [];

        // The examples are names already, not ids.
        const entityOf = (id: string): ShownEntity => shown.find(({ name }) => name === id) ?? { name: id, values: {} };
        const value = linkValue && linkValueExample(linkValue);
        const links = shown.map(({ name }) => ({ entity: name, ...(value ? { value } : {}) }));

        return [[key, linkSegments(links, null, entityOf, formats, linkValue, fields[key])]];
    });

    const galleries = properties
        .filter(({ kind }) => kind === 'gallery')
        .map(({ key }): [string, ShownGallery] => [key, galleryExample]);

    const items = properties
        .filter(({ kind }) => kind === 'item')
        .flatMap((property) =>
            (property.other_label ? sidesOf(property.key) : [property.key]).map((key, side): [string, Segment[]] => [
                key,
                [
                    { text: linkedItemExamples[side], secondary: false },
                    ...(showsItemTypes(property) && singular ? [typeSuffix(singular)] : []),
                ],
            ]),
        );

    return {
        ...titleValues,
        ...Object.fromEntries(entities),
        ...Object.fromEntries(galleries),
        ...Object.fromEntries(items),
    };
}
