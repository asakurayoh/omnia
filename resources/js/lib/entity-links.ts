import { isGallery } from '@/lib/galleries';
import { savedImage } from '@/lib/images';
import type { Locale, Translate } from '@/lib/i18n';
import {
    type CardValues,
    type EntityRef,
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
import { itemSegments, withSides } from '@/lib/item-links';
import { readLink, type StoredValues } from '@/lib/item-values';
import { type Formats, formatValue } from '@/lib/formats';
import { uncopiedHyphen } from '@/lib/property-rules';
import type {
    Entity,
    EntityField,
    EntityType,
    ItemValue,
    LinkedEntity,
    LinkedItem,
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

/** The address of the page of an entity, when its type gives it one. */
export function entityPage(type: Pick<EntityType, 'slug' | 'has_page'> | undefined, id: string): string | undefined {
    return type?.has_page ? `/entities/${type.slug}/${id}` : undefined;
}

/**
 * Where an entity that one of `properties` links to, or associates with another, leads: to its page, if any. `shown` is
 * the entity whose page this is, which leads nowhere.
 */
export function entityPages(
    entityTypes: EntityType[],
    properties: Pick<Property, 'id' | 'entity_type_id' | 'link_value'>[],
    shown?: string,
): (entity: EntityRef) => string | undefined {
    const types = new Map(entityTypes.map((type) => [type.id, type]));
    const linking = new Map(properties.map((property) => [property.id, property]));

    return ({ id, property, isValue }) => {
        if (id === shown) return undefined;
        const found = linking.get(property);
        const type = isValue ? found?.link_value?.entity_type_id : found?.entity_type_id;

        return entityPage(types.get(type ?? ''), id);
    };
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

/** What a card shows of the value associated with an entity of `property`: a yes/no is its label, when it's yes. */
function linkValueSegment(
    value: ItemValue | undefined,
    linkValue: LinkValue,
    entityOf: ShownEntityOf,
    formats: Formats,
    property: string,
): Segment {
    const plain = (text: string): Segment => ({ text, secondary: false });

    switch (linkValue.kind) {
        case 'boolean':
            return plain(value === true ? linkValue.label : '');
        case 'entity': {
            if (typeof value !== 'string') return plain('');
            const { id, name } = entityOf(value, linkValue.entity_type_id);

            return id === undefined ? plain(name) : { ...plain(name), entity: { id, property, isValue: true } };
        }
        default:
            return plain(formatValue(linkValue, String(value ?? ''), formats, uncopiedHyphen));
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
    const values = new Map<string, Segment[][]>();
    for (const { entity, value } of links.map(readLink)) {
        const shown = linkValue && linkValueSegment(value, linkValue, entityOf, formats, property);
        values.set(entity, [...(values.get(entity) ?? []), ...(shown?.text ? [[shown]] : [])]);
    }

    return joinEntities(
        [...values].map(([entity, shown]) =>
            joinEntries([
                renderEntity(entityOf(entity, entityType), { property, fields, secondary: false }),
                ...(shown.length > 0
                    ? [
                          [
                              { text: '(', secondary: false },
                              ...joinEntities(shown, false),
                              { text: ')', secondary: false },
                          ],
                      ]
                    : []),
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

            return Array.isArray(links) && !isGallery(links) && property.kind !== 'gallery' && property.kind !== 'item'
                ? [[property.id, show(links, property)]]
                : [];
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
 * The values of an item or an entity as the rest of its card shows them: its entities by the `fields` of their
 * property, or by their names, with the values associated with them. The hyphens of a format aren't copied, those of
 * `entityOf` included. `linkedItems` gives the items that its links lead to.
 */
export function withDetails(
    properties: Property[],
    values: StoredValues,
    entityOf: ShownEntityOf,
    formats: Formats,
    fields: CardFields = {},
    path = '',
    linkedItems?: { of: (id: string) => LinkedItem | undefined; t: Translate },
): CardValues {
    const galleries = Object.entries(values).flatMap(([id, value]) =>
        isGallery(value) ? [[id, { images: value.map((image) => savedImage(path, image)) }]] : [],
    );

    const items = withSides(properties).flatMap((property): [string, Segment[]][] => {
        const ids = values[property.id];
        if (property.kind !== 'item' || !linkedItems || !Array.isArray(ids)) return [];

        return [
            [
                property.id,
                itemSegments(
                    (ids as StoredLink[]).map((id) => readLink(id).entity),
                    property,
                    linkedItems.of,
                    linkedItems.t,
                ),
            ],
        ];
    });

    return {
        ...shownTexts(properties, values, formats, uncopiedHyphen),
        ...mapLinks(properties, values, (links, { id, entity_type_id: type, link_value: linkValue }) =>
            linkSegments(links, type, entityOf, formats, linkValue, fields[id], id),
        ),
        ...(Object.fromEntries(galleries) as CardValues),
        ...Object.fromEntries(items),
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
