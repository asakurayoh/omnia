import type { Translate } from '@/lib/i18n';
import { plainText, renderHeader, untitled, type Values } from '@/lib/item-header';
import { readLink, type StoredValues } from '@/lib/item-values';
import { showText, uncopiedHyphen } from '@/lib/property-rules';
import type { Entity, EntityType, ItemValue, LinkValue, Property, StoredLink } from '@/types';

/** Titles by entity id; `null` for an untitled entity. */
export type EntityTitles = Record<string, string | null>;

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
    const rendered = renderHeader(
        type.header.templates,
        withTitles(type.properties, entity.values, (id) => id),
    );

    return { title: rendered && plainText(rendered.title), subtitle: rendered ? plainText(rendered.subtitle) : '' };
}

/** The name of an entity, by its id and that of its type. */
export type NameOf = (id: string, entityType: string | null | undefined) => string;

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
 * The values of an item with each text in the format of its property, and each list of entities as text: their names
 * alone in a title or a subtitle, and the values associated with them too on its card (`withValues`), where the hyphens
 * of a format aren't copied.
 */
export function withTitles(properties: Property[], values: StoredValues, nameOf: NameOf, withValues = false): Values {
    const linked = new Map(properties.map((property) => [property.id, property]));

    return Object.fromEntries(
        Object.entries(values).map(([id, value]) => {
            const property = linked.get(id);
            if (!Array.isArray(value)) {
                const hyphen = withValues ? uncopiedHyphen : '-';

                return [id, typeof value === 'string' ? showText(property?.rules?.format, value, hyphen) : value];
            }
            if (!property) return [id, null];

            return [id, linksText(value, property.entity_type_id, nameOf, withValues ? property.link_value : null)];
        }),
    );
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
