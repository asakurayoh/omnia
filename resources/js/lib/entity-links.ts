import type { Locale, Translate } from '@/lib/i18n';
import {
    type CardValues,
    joinEntities,
    joinEntries,
    plainText,
    renderEntity,
    renderHeader,
    type Segment,
    type ShownEntity,
    type TitleValues,
    untitled,
    type Values,
} from '@/lib/item-header';
import type { CardFields } from '@/lib/item-layout';
import { readLink, type StoredValues } from '@/lib/item-values';
import { type Formats, formatValue } from '@/lib/formats';
import { uncopiedHyphen } from '@/lib/property-rules';
import type {
    Entity,
    EntityField,
    EntityType,
    ItemValue,
    LinkedEntity,
    LinkValue,
    Property,
    StoredLink,
} from '@/types';

/** Entities by id. */
export type LinkedEntities = Record<string, LinkedEntity>;

/** The title of an entity, or “Untitled author” when it has none. */
export function entityName(
    type: Pick<EntityType, 'singular'> | undefined,
    title: string | null | undefined,
    t: Translate,
): string {
    return title ?? untitled(type?.singular ?? '', t);
}

/** The title and the subtitle of an entity as plain text; the title is `null` when it's untitled. */
export type Heading = { title: string | null; subtitle: string };

/** Those that its type's header gives, with the entities it links to from `entityOf`. */
export function entityHeading(type: EntityType, entity: Entity, entityOf: ShownEntityOf, formats: Formats): Heading {
    const rendered = renderHeader(type.header.templates, withTitles(type.properties, entity.values, entityOf, formats));

    return { title: rendered && plainText(rendered.title), subtitle: rendered ? plainText(rendered.subtitle) : '' };
}

/** The name of an entity, by its id and that of its type. */
export type NameOf = (id: string, entityType: string | null | undefined) => string;

/** An entity as a title or a card shows it, by its id and that of its type. */
export type ShownEntityOf = (id: string, entityType: string | null | undefined) => ShownEntity;

/** What a card shows of the value associated with an entity: a yes/no is its label, when it's yes. */
function linkValueText(
    value: ItemValue | undefined,
    linkValue: LinkValue,
    entityOf: ShownEntityOf,
    formats: Formats,
): string {
    switch (linkValue.kind) {
        case 'boolean':
            return value === true ? linkValue.label : '';
        case 'entity':
            return typeof value === 'string' ? entityOf(value, linkValue.entity_type_id).name : '';
        default:
            return formatValue(linkValue, String(value ?? ''), formats, uncopiedHyphen);
    }
}

/**
 * The entities of a property, separated by commas, each once, at the place of its first row: the `fields` that have a
 * value, or its name. With `linkValue`, each is followed by the values associated with it, like “Keanu Reeves ·
 * Canadian (Neo, Thomas Anderson)”. `property` is the key of the property.
 */
export function linkSegments(
    links: StoredLink[],
    entityType: string | null | undefined,
    entityOf: ShownEntityOf,
    formats: Formats,
    linkValue?: LinkValue | null,
    fields: EntityField[] = [],
    property = '',
): Segment[] {
    const values = new Map<string, string[]>();
    for (const { entity, value } of links.map(readLink)) {
        const text = linkValue ? linkValueText(value, linkValue, entityOf, formats) : '';
        values.set(entity, [...(values.get(entity) ?? []), ...(text ? [text] : [])]);
    }

    return joinEntities(
        [...values].map(([entity, texts]) =>
            joinEntries([
                renderEntity(entityOf(entity, entityType), { property, fields, secondary: false }),
                ...(texts.length > 0 ? [[{ text: `(${texts.join(', ')})`, secondary: false }]] : []),
            ]),
        ),
        false,
    );
}

/** The same as plain text, each entity by its name, for the activity log, whose texts have no format. */
export function linksText(
    links: StoredLink[],
    entityType: string | null | undefined,
    nameOf: NameOf,
    locale: Locale,
    linkValue?: LinkValue | null,
): string {
    const entityOf: ShownEntityOf = (id, type) => ({ name: nameOf(id, type), values: {} });

    return plainText(linkSegments(links, entityType, entityOf, { ranges: {}, locale }, linkValue));
}

/**
 * The values other than links with each text in the format of its property, whose hyphens are `hyphen`, and each date in
 * words. What is shown of an entity has no other: fields go one level deep only.
 */
export function shownTexts(properties: Property[], values: StoredValues, formats: Formats, hyphen = '-'): Values {
    const byId = new Map(properties.map((property) => [property.id, property]));

    return Object.fromEntries(
        Object.entries(values).map(([id, value]) => {
            if (Array.isArray(value)) return [id, null];

            const property = byId.get(id);
            const isText = property && typeof value === 'string';

            return [id, isText ? formatValue(property, value, formats, hyphen) : value];
        }),
    );
}

/** `values` with what `show` makes of each list of links. */
function mapLinks<T>(
    properties: Property[],
    values: StoredValues,
    show: (links: StoredLink[], property: Property) => T,
): Record<string, T> {
    return Object.fromEntries(
        properties.flatMap((property) => {
            const links = values[property.id];

            return Array.isArray(links) ? [[property.id, show(links, property)]] : [];
        }),
    );
}

/**
 * The values of an item or an entity as its title and subtitle show them: each entity of a property once, whatever its
 * value there.
 */
export function withTitles(
    properties: Property[],
    values: StoredValues,
    entityOf: ShownEntityOf,
    formats: Formats,
): TitleValues {
    return {
        ...shownTexts(properties, values, formats),
        ...mapLinks(properties, values, (links, { entity_type_id: type }) =>
            [...new Set(links.map((link) => readLink(link).entity))].map((entity) => entityOf(entity, type)),
        ),
    };
}

/**
 * The values of an item or an entity as the rest of its card shows them: its entities by the `fields` of their property,
 * or by their names, with the values associated with them. The hyphens of a format aren't copied, those of `entityOf`
 * included.
 */
export function withDetails(
    properties: Property[],
    values: StoredValues,
    entityOf: ShownEntityOf,
    formats: Formats,
    fields: CardFields = {},
): CardValues {
    return {
        ...shownTexts(properties, values, formats, uncopiedHyphen),
        ...mapLinks(properties, values, (links, { id, entity_type_id: type, link_value: linkValue }) =>
            linkSegments(links, type, entityOf, formats, linkValue, fields[id], id),
        ),
    };
}

/** The first text property of the titles that a type gives its entities, which takes the text typed in a search. */
export function titleTextProperty({
    header,
    properties,
}: Pick<EntityType, 'header' | 'properties'>): string | undefined {
    const texts = new Set(properties.filter(({ kind }) => kind === 'text').map(({ id }) => id));

    return header.templates
        .flatMap(({ title }) => title)
        .map(({ property }) => property)
        .find((id) => texts.has(id));
}
