import { createContext, useContext, useState } from 'react';

import {
    entityHeading,
    entityName,
    type LinkedEntities,
    type NameOf,
    shownTexts,
    withDetails,
    withTitles,
} from '@/lib/entity-links';
import { useTranslation } from '@/lib/i18n';
import type { TitleValues, Values } from '@/lib/item-header';
import type { StoredValues } from '@/lib/item-values';
import type { Entity, EntityType, Property } from '@/types';

/** The entities that the items of a page link to or associate with them, by the ids of their types. */
export type EntityLinks = {
    typeOf: (entityType: string | null | undefined) => EntityType | undefined;
    /** The title of an entity the page knows, or “Untitled author”. */
    nameOf: NameOf;
    /** The values of an item with its entities, as titles show them. */
    named: (properties: Property[], values: StoredValues) => TitleValues;
    /** The values with the names of its entities and what is associated with them, as its card shows them. */
    detailed: (properties: Property[], values: StoredValues) => Values;
    /** Keeps an entity chosen in a field, or just added, which the page has only once an item uses it. */
    remember: (entity: Entity) => void;
};

/** `entityTypes` have their properties; `linked` are the entities in use. */
export function useEntityLinks(entityTypes: EntityType[], linked: LinkedEntities): EntityLinks {
    const t = useTranslation();
    const types = new Map(entityTypes.map((type) => [type.id, type]));
    const [chosen, setChosen] = useState<LinkedEntities>({});

    const typeOf: EntityLinks['typeOf'] = (entityType) => types.get(entityType ?? '');
    const nameOf: NameOf = (id, entityType) =>
        entityName(typeOf(entityType), linked[id]?.title ?? chosen[id]?.title, t);
    const valuesOf = (id: string, entityType: string | null | undefined) =>
        shownTexts(typeOf(entityType)?.properties ?? [], (linked[id] ?? chosen[id])?.values ?? {});
    const remember = (entity: Entity) => {
        const type = types.get(entity.entity_type_id);
        if (!type) return;

        const { title } = entityHeading(type, entity);
        setChosen((known) => ({ ...known, [entity.id]: { title, values: entity.values } }));
    };

    return {
        typeOf,
        nameOf,
        named: (properties, values) =>
            withTitles(properties, values, (id, entityType) => ({
                name: nameOf(id, entityType),
                values: valuesOf(id, entityType),
            })),
        detailed: (properties, values) => withDetails(properties, values, nameOf),
        remember,
    };
}

/** What a page without items has: entities themselves link to nothing. */
const noLinks: EntityLinks = {
    typeOf: () => undefined,
    nameOf: (id) => id,
    named: (properties, values) => shownTexts(properties, values),
    detailed: (properties, values) => withDetails(properties, values, (id) => id),
    remember: () => {},
};

export const EntityLinksContext = createContext(noLinks);

export function useLinkedEntities(): EntityLinks {
    return useContext(EntityLinksContext);
}
