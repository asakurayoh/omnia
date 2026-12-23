import type { Translate } from '@/lib/i18n';
import { plainText, renderHeader, type ShownEntity, type TitleValues, untitled, type Values } from '@/lib/item-header';
import { readLink, type StoredValues } from '@/lib/item-values';
import { showText, uncopiedHyphen } from '@/lib/property-rules';
import type { Entity, EntityType, ItemValue, LinkedEntity, LinkValue, Property, StoredLink } from '@/types';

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

/** The title and the subtitle of an entity from its type's header, as plain text; the title is `null` when it's untitled. */
export function entityHeading(type: EntityType, entity: Entity): { title: string | null; subtitle: string } {
    const rendered = renderHeader(type.header.templates, shownTexts(type.properties, entity.values));

    return { title: rendered && plainText(rendered.title), subtitle: rendered ? plainText(rendered.subtitle) : '' };
}

/** The name of an entity, by its id and that of its type. */
export type NameOf = (id: string, entityType: string | null | undefined) => string;

/** An entity as a title shows it, by its id and that of its type. */
export type ShownEntityOf = (id: string, entityType: string | null | undefined) => ShownEntity;

/** What a card shows of the value associated with an entity: a yes/no is its label, when it's yes. */
function linkValueText(value: ItemValue | undefined, linkValue: LinkValue, nameOf: NameOf): string {
    switch (linkValue.kind) {
        case 'boolean':
            return value === true ? linkValue.label : '';
        case 'entity':
            return typeof value === 'string' ? nameOf(value, linkValue.entity_type_id) : '';
        default:
            return showText(linkValue.rules?.format, String(value ?? ''), uncopiedHyphen);
    }
}

/**
 * The entities of a property, separated by commas, each once, at the place of its first row. With `linkValue`, each is
 * followed by the values associated with it, like “Keanu Reeves (Neo, Thomas Anderson)”.
 */
export function linksText(
    links: StoredLink[],
    entityType: string | null | undefined,
    nameOf: NameOf,
    linkValue?: LinkValue | null,
): string {
    const values = new Map<string, string[]>();
    for (const { entity, value } of links.map(readLink)) {
        const text = linkValue ? linkValueText(value, linkValue, nameOf) : '';
        values.set(entity, [...(values.get(entity) ?? []), ...(text ? [text] : [])]);
    }

    return [...values]
        .map(([entity, texts]) => {
            const name = nameOf(entity, entityType);

            return texts.length > 0 ? `${name} (${texts.join(', ')})` : name;
        })
        .join(', ');
}

/**
 * The values other than links with each text in the format of its property, whose hyphens are `hyphen`: an entity has no
 * other, since it links to nothing.
 */
export function shownTexts(properties: Property[], values: StoredValues, hyphen = '-'): Values {
    const rules = new Map(properties.map((property) => [property.id, property.rules]));

    return Object.fromEntries(
        Object.entries(values).map(([id, value]) => {
            if (Array.isArray(value)) return [id, null];

            return [id, typeof value === 'string' ? showText(rules.get(id)?.format, value, hyphen) : value];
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

/** The values of an item as its title and subtitle show them: each entity of a property once, whatever its value there. */
export function withTitles(properties: Property[], values: StoredValues, entityOf: ShownEntityOf): TitleValues {
    return {
        ...shownTexts(properties, values),
        ...mapLinks(properties, values, (links, { entity_type_id: type }) =>
            [...new Set(links.map((link) => readLink(link).entity))].map((entity) => entityOf(entity, type)),
        ),
    };
}

/**
 * The values of an item as the rest of its card shows them: the names of its entities as text, with the values
 * associated with them, and the hyphens of a format aren't copied.
 */
export function withDetails(properties: Property[], values: StoredValues, nameOf: NameOf): Values {
    return {
        ...shownTexts(properties, values, uncopiedHyphen),
        ...mapLinks(properties, values, (links, { entity_type_id: type, link_value: linkValue }) =>
            linksText(links, type, nameOf, linkValue),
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
