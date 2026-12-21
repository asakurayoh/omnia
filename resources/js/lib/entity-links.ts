import type { Translate } from '@/lib/i18n';
import { renderHeader, untitled, type Values } from '@/lib/item-header';
import type { Entity, EntityType, ItemValue, Property } from '@/types';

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

/** The title and the subtitle of an entity from its type's header; the title is `null` when it's untitled. */
export function entityHeading(type: EntityType, entity: Entity): { title: string | null; subtitle: string } {
    const rendered = renderHeader(type.header.templates, entity.values);

    return { title: rendered?.title ?? null, subtitle: rendered?.subtitle ?? '' };
}

/** The values of an item with each list of entities as text, their names separated by commas, as cards and titles show them. */
export function withTitles(
    properties: Property[],
    values: Record<string, ItemValue | string[] | null>,
    nameOf: (id: string, property: Property) => string,
): Values {
    const linked = new Map(properties.map((property) => [property.id, property]));

    return Object.fromEntries(
        Object.entries(values).map(([id, value]) => {
            if (!Array.isArray(value)) return [id, value];
            const property = linked.get(id);

            return [id, property ? value.map((entity) => nameOf(entity, property)).join(', ') : null];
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
