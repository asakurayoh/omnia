import { createContext, useContext, useState } from 'react';

import {
    entityHeading,
    entityName,
    type LinkedEntities,
    type NameOf,
    type ShownEntityOf,
    shownTexts,
    withDetails,
    withTitles,
} from '@/lib/entity-links';
import { useTranslation } from '@/lib/i18n';
import type { CardValues, TitleValues } from '@/lib/item-header';
import type { CardFields } from '@/lib/item-layout';
import type { StoredValues } from '@/lib/item-values';
import { uncopiedHyphen } from '@/lib/property-rules';
import type { Entity, EntityType, Property } from '@/types';

/** The entities that the items of a page link to or associate with them, by the ids of their types. */
export type EntityLinks = {
    typeOf: (entityType: string | null | undefined) => EntityType | undefined;
    /** The title of an entity the page knows, or “Untitled author”. */
    nameOf: NameOf;
    /** The values of an item with its entities, as titles show them. */
    named: (properties: Property[], values: StoredValues) => TitleValues;
    /** The values with its entities and what is associated with them, as its card shows them, by their `fields`. */
    detailed: (properties: Property[], values: StoredValues, fields?: CardFields) => CardValues;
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
    const entityWith =
        (hyphen?: string): ShownEntityOf =>
        (id, entityType) => ({
            name: nameOf(id, entityType),
            values: shownTexts(typeOf(entityType)?.properties ?? [], (linked[id] ?? chosen[id])?.values ?? {}, hyphen),
        });
    const remember = (entity: Entity) => {
        const type = types.get(entity.entity_type_id);
        if (!type) return;

        const { title } = entityHeading(type, entity);
        setChosen((known) => ({ ...known, [entity.id]: { title, values: entity.values } }));
    };

    return {
        typeOf,
        nameOf,
        named: (properties, values) => withTitles(properties, values, entityWith()),
        detailed: (properties, values, fields) => withDetails(properties, values, entityWith(uncopiedHyphen), fields),
        remember,
    };
}

/** What a page without items has: entities themselves link to nothing. */
const noLinks: EntityLinks = {
    typeOf: () => undefined,
    nameOf: (id) => id,
    named: (properties, values) => shownTexts(properties, values),
    detailed: (properties, values) => withDetails(properties, values, (id) => ({ name: id, values: {} })),
    remember: () => {},
};

export const EntityLinksContext = createContext(noLinks);

export function useLinkedEntities(): EntityLinks {
    return useContext(EntityLinksContext);
}
