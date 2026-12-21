import { createContext, useContext, useState } from 'react';

import { type EntityTitles, entityHeading, entityName, withTitles } from '@/lib/entity-links';
import { useTranslation } from '@/lib/i18n';
import type { Values } from '@/lib/item-header';
import type { Entity, EntityType, ItemValue, Property } from '@/types';

/** The entities that the items of a page link to, by the properties that link to them. */
export type EntityLinks = {
    typeOf: (property: Property) => EntityType | undefined;
    /** The title of an entity the page knows, or “Untitled author”. */
    nameOf: (id: string, property: Property) => string;
    /** The values of an item with the names of its entities, as cards and titles show them. */
    named: (properties: Property[], values: Record<string, ItemValue | string[] | null>) => Values;
    /** Keeps the title of an entity chosen in a field, or just added, which the page has only once an item uses it. */
    remember: (entity: Entity) => void;
};

/** `entityTypes` have their properties; `titles` are those of the entities in use. */
export function useEntityLinks(entityTypes: EntityType[], titles: EntityTitles): EntityLinks {
    const t = useTranslation();
    const types = new Map(entityTypes.map((type) => [type.id, type]));
    const [chosen, setChosen] = useState<EntityTitles>({});

    const typeOf = (property: Property) => types.get(property.entity_type_id ?? '');
    const nameOf = (id: string, property: Property) => entityName(typeOf(property), titles[id] ?? chosen[id], t);
    const remember = (entity: Entity) => {
        const type = types.get(entity.entity_type_id);
        if (type) setChosen((known) => ({ ...known, [entity.id]: entityHeading(type, entity).title }));
    };

    return {
        typeOf,
        nameOf,
        named: (properties, values) => withTitles(properties, values, nameOf),
        remember,
    };
}

/** What a page without items has: entities themselves link to nothing. */
const noLinks: EntityLinks = {
    typeOf: () => undefined,
    nameOf: (id) => id,
    named: (properties, values) => withTitles(properties, values, (id) => id),
    remember: () => {},
};

export const EntityLinksContext = createContext(noLinks);

export function useLinkedEntities(): EntityLinks {
    return useContext(EntityLinksContext);
}
