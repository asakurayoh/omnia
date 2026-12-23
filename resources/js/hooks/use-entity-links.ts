import { createContext, useContext, useState } from 'react';

import { useIsbnRanges } from '@/hooks/use-isbn-ranges';
import {
    entityHeading,
    entityName,
    type Heading,
    type LinkedEntities,
    type NameOf,
    type ShownEntityOf,
    shownTexts,
    withDetails,
    withTitles,
} from '@/lib/entity-links';
import { useTranslation } from '@/lib/i18n';
import type { CardValues, TitleValues } from '@/lib/item-header';
import type { IsbnRanges } from '@/lib/isbn';
import type { CardFields } from '@/lib/item-layout';
import type { StoredValues } from '@/lib/item-values';
import { uncopiedHyphen } from '@/lib/property-rules';
import type { Entity, EntityType, Property } from '@/types';

/** The entities that the items or the entities of a page name, by the ids of their types. */
export type EntityLinks = {
    typeOf: (entityType: string | null | undefined) => EntityType | undefined;
    /** The title of an entity the page knows, or “Untitled author”. */
    nameOf: NameOf;
    /** The values of an item or an entity with its entities, as titles show them. */
    named: (properties: Property[], values: StoredValues) => TitleValues;
    /** The values with its entities and what is associated with them, as its card shows them, by their `fields`. */
    detailed: (properties: Property[], values: StoredValues, fields?: CardFields) => CardValues;
    /** The heading of an entity; `others` are entities it links to that the page may not know. */
    headingOf: (entity: Entity, others?: LinkedEntities) => Heading;
    /** Keeps an entity chosen in a field, or just added, which the page has only once something saved links to it. */
    remember: (entity: Entity, title?: string | null) => void;
};

/** `entityTypes` have their properties; `linked` are the entities in use. */
export function useEntityLinks(entityTypes: EntityType[], linked: LinkedEntities): EntityLinks {
    const t = useTranslation();
    const ranges = useIsbnRanges();
    const types = new Map(entityTypes.map((type) => [type.id, type]));
    const [chosen, setChosen] = useState<LinkedEntities>({});

    const typeOf: EntityLinks['typeOf'] = (entityType) => types.get(entityType ?? '');
    const nameOf: NameOf = (id, entityType) =>
        entityName(typeOf(entityType), linked[id]?.title ?? chosen[id]?.title, t);
    const entityWith =
        (hyphen?: string, others: LinkedEntities = {}): ShownEntityOf =>
        (id, entityType) => ({
            name: others[id] ? entityName(typeOf(entityType), others[id].title, t) : nameOf(id, entityType),
            values: shownTexts(
                typeOf(entityType)?.properties ?? [],
                // The page only has the values it shows itself: the header of an entity chosen may show others.
                { ...others[id]?.values, ...chosen[id]?.values, ...linked[id]?.values },
                ranges,
                hyphen,
            ),
        });
    const headingOf: EntityLinks['headingOf'] = (entity, others) => {
        const type = types.get(entity.entity_type_id);

        return type
            ? entityHeading(type, entity, entityWith(undefined, others), ranges)
            : { title: null, subtitle: '' };
    };
    const remember: EntityLinks['remember'] = (entity, title = headingOf(entity).title) =>
        setChosen((known) => ({ ...known, [entity.id]: { title, values: entity.values } }));

    return {
        typeOf,
        nameOf,
        named: (properties, values) => withTitles(properties, values, entityWith(), ranges),
        detailed: (properties, values, fields) =>
            withDetails(properties, values, entityWith(uncopiedHyphen), ranges, fields),
        headingOf,
        remember,
    };
}

/** What a page without items nor entities has. */
const noLinks = (ranges: IsbnRanges): EntityLinks => ({
    typeOf: () => undefined,
    nameOf: (id) => id,
    named: (properties, values) => shownTexts(properties, values, ranges),
    detailed: (properties, values) => withDetails(properties, values, (id) => ({ name: id, values: {} }), ranges),
    headingOf: () => ({ title: null, subtitle: '' }),
    remember: () => {},
});

export const EntityLinksContext = createContext<EntityLinks | null>(null);

export function useLinkedEntities(): EntityLinks {
    const ranges = useIsbnRanges();

    return useContext(EntityLinksContext) ?? noLinks(ranges);
}
