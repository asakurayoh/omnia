import { createContext, useContext, useState } from 'react';

import { useFormats } from '@/hooks/use-formats';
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
import type { Formats } from '@/lib/formats';
import type { CardFields } from '@/lib/item-layout';
import type { StoredValues } from '@/lib/item-values';
import { uncopiedHyphen } from '@/lib/property-rules';
import type { LinkedItems } from '@/lib/item-links';
import type { Entity, EntityType, LinkedItem, Property } from '@/types';

const noItems: LinkedItems = {};

/** The entities that the items or the entities of a page name, by the ids of their types, and the items they link to. */
export type EntityLinks = {
    typeOf: (entityType: string | null | undefined) => EntityType | undefined;
    /** The title of an entity the page knows, or “Untitled author”. */
    nameOf: NameOf;
    /** The values of an item or an entity with its entities, as titles show them. */
    named: (properties: Property[], values: StoredValues) => TitleValues;
    /**
     * The values with its entities and what is associated with them, as its card shows them, by their `fields`, and the
     * images of its galleries, under its address, `path`.
     */
    detailed: (properties: Property[], values: StoredValues, fields?: CardFields, path?: string) => CardValues;
    /** The heading of an entity; `others` are entities it links to that the page may not know. */
    headingOf: (entity: Entity, others?: LinkedEntities) => Heading;
    /** An item that another one links to. */
    itemOf: (id: string) => LinkedItem | undefined;
    /** Keeps an item chosen in a field, as `remember` does. */
    rememberItem: (id: string, item: LinkedItem) => void;
    /** Keeps an entity chosen in a field, or just added, which the page has only once something saved links to it. */
    remember: (entity: Entity, title?: string | null) => void;
};

/** `entityTypes` have their properties; `linked` are the entities in use, and `linkedItems` the items. */
export function useEntityLinks(
    entityTypes: EntityType[],
    linked: LinkedEntities,
    linkedItems: LinkedItems = noItems,
): EntityLinks {
    const t = useTranslation();
    const formats = useFormats();
    const types = new Map(entityTypes.map((type) => [type.id, type]));
    const [chosen, setChosen] = useState<LinkedEntities>({});
    const [chosenItems, setChosenItems] = useState<LinkedItems>({});

    const typeOf: EntityLinks['typeOf'] = (entityType) => types.get(entityType ?? '');
    const nameOf: NameOf = (id, entityType) =>
        entityName(typeOf(entityType), linked[id]?.title ?? chosen[id]?.title, t);
    const entityWith =
        (hyphen?: string, others: LinkedEntities = {}): ShownEntityOf =>
        (id, entityType) => ({
            id,
            name: others[id] ? entityName(typeOf(entityType), others[id].title, t) : nameOf(id, entityType),
            values: shownTexts(
                typeOf(entityType)?.properties ?? [],
                // The page only has the values it shows itself: the header of an entity chosen may show others.
                { ...others[id]?.values, ...chosen[id]?.values, ...linked[id]?.values },
                formats,
                hyphen,
            ),
        });
    const itemOf: EntityLinks['itemOf'] = (id) => linkedItems[id] ?? chosenItems[id];
    const headingOf: EntityLinks['headingOf'] = (entity, others) => {
        const type = types.get(entity.entity_type_id);

        return type
            ? entityHeading(type, entity, entityWith(undefined, others), formats)
            : { title: null, subtitle: '' };
    };
    const remember: EntityLinks['remember'] = (entity, title = headingOf(entity).title) =>
        setChosen((known) => ({ ...known, [entity.id]: { title, values: entity.values } }));

    return {
        typeOf,
        nameOf,
        named: (properties, values) => withTitles(properties, values, entityWith(), formats),
        detailed: (properties, values, fields, path) =>
            withDetails(properties, values, entityWith(uncopiedHyphen), formats, fields, path, { of: itemOf, t }),
        itemOf,
        rememberItem: (id, item) => setChosenItems((known) => ({ ...known, [id]: item })),
        headingOf,
        remember,
    };
}

/** What a page without items nor entities has. */
const noLinks = (formats: Formats): EntityLinks => ({
    typeOf: () => undefined,
    nameOf: (id) => id,
    named: (properties, values) => shownTexts(properties, values, formats),
    detailed: (properties, values) => withDetails(properties, values, (id) => ({ name: id, values: {} }), formats),
    itemOf: () => undefined,
    rememberItem: () => {},
    headingOf: () => ({ title: null, subtitle: '' }),
    remember: () => {},
});

export const EntityLinksContext = createContext<EntityLinks | null>(null);

export function useLinkedEntities(): EntityLinks {
    const formats = useFormats();

    return useContext(EntityLinksContext) ?? noLinks(formats);
}
