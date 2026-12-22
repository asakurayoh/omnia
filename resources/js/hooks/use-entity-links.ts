import { createContext, useContext, useState } from 'react';

import { type EntityTitles, entityHeading, entityName, type NameOf, withTitles } from '@/lib/entity-links';
import { useTranslation } from '@/lib/i18n';
import type { Values } from '@/lib/item-header';
import type { StoredValues } from '@/lib/item-values';
import type { Entity, EntityType, Property } from '@/types';

/** The entities that the items of a page link to or associate with them, by the ids of their types. */
export type EntityLinks = {
    typeOf: (entityType: string | null | undefined) => EntityType | undefined;
    /** The title of an entity the page knows, or “Untitled author”. */
    nameOf: NameOf;
    /** The values of an item with the names of its entities, as titles show them. */
    named: (properties: Property[], values: StoredValues) => Values;
    /** The same, with the values associated with the entities, as its card shows them. */
    detailed: (properties: Property[], values: StoredValues) => Values;
    /** Keeps the title of an entity chosen in a field, or just added, which the page has only once an item uses it. */
    remember: (entity: Entity) => void;
};

/** `entityTypes` have their properties; `titles` are those of the entities in use. */
export function useEntityLinks(entityTypes: EntityType[], titles: EntityTitles): EntityLinks {
    const t = useTranslation();
    const types = new Map(entityTypes.map((type) => [type.id, type]));
    const [chosen, setChosen] = useState<EntityTitles>({});

    const typeOf: EntityLinks['typeOf'] = (entityType) => types.get(entityType ?? '');
    const nameOf: NameOf = (id, entityType) => entityName(typeOf(entityType), titles[id] ?? chosen[id], t);
    const remember = (entity: Entity) => {
        const type = types.get(entity.entity_type_id);
        if (type) setChosen((known) => ({ ...known, [entity.id]: entityHeading(type, entity).title }));
    };

    return {
        typeOf,
        nameOf,
        named: (properties, values) => withTitles(properties, values, nameOf),
        detailed: (properties, values) => withTitles(properties, values, nameOf, true),
        remember,
    };
}

/** What a page without items has: entities themselves link to nothing. */
const noLinks: EntityLinks = {
    typeOf: () => undefined,
    nameOf: (id) => id,
    named: (properties, values) => withTitles(properties, values, (id) => id),
    detailed: (properties, values) => withTitles(properties, values, (id) => id),
    remember: () => {},
};

export const EntityLinksContext = createContext(noLinks);

export function useLinkedEntities(): EntityLinks {
    return useContext(EntityLinksContext);
}
