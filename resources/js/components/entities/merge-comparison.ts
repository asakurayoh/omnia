import { countText } from '@/components/items/item-title';
import { isOne, type Translate } from '@/lib/i18n';
import { type CardValues, hasValue } from '@/lib/item-header';
import type { LinkedEntities } from '@/lib/entity-links';
import type { Entity, EntityType, Property } from '@/types';

/** Two entities before they are merged, as the server sends them. */
export type Comparison = {
    /** The one that the dialog opened on, then the other. */
    entities: [Entity, Entity];
    /** Those that `entities` link to, by id. */
    linkedEntities: LinkedEntities;
    /** How many items, of every user, use each, by entity id, without those at 0. */
    itemCounts: Record<string, number>;
    /** How many entities of each type use each, by entity id then type id, without what one of the two links. */
    entityCounts: Record<string, Record<string, number>>;
};

/** Those that at least one of the two has a value for, without the one that is the whole title, which names it already. */
export function comparedProperties({ header, properties }: EntityType, values: CardValues[]): Property[] {
    const isTitle = ({ id }: Property) =>
        header.templates.length > 0 &&
        header.templates.every(
            ({ title }) => title.length === 1 && title[0].property === id && title[0].fields.length === 0,
        );

    return properties.filter((property) => !isTitle(property) && values.some((shown) => hasValue(shown, property.id)));
}

/** What uses an entity, and how many they are. */
export type Users = {
    count: number;
    /** “4 items and 2 publishers”. */
    text: string;
    /** The same as the subject of a sentence: “2 publishers and 4 items, in all collections,”. */
    subject: string;
};

export function usersOf(
    entity: string,
    { itemCounts, entityCounts }: Pick<Comparison, 'itemCounts' | 'entityCounts'>,
    entityTypes: Pick<EntityType, 'id' | 'singular' | 'plural'>[],
    t: Translate,
): Users {
    const count = itemCounts[entity] ?? 0;
    const byType = entityCounts[entity] ?? {};
    const types = entityTypes.filter(({ id }) => byType[id]);
    const entities = types.map((type) => countText(type, byType[type.id], t));
    const form = isOne(count, t) ? 'one' : 'other';
    const items = (key: 'entities.merge_items' | 'entities.merge_all_items') =>
        count > 0 ? [t(`${key}_${form}`, { count })] : [];

    return {
        count: types.reduce((total, { id }) => total + byType[id], count),
        text: t.list([...items('entities.merge_items'), ...entities]),
        subject: t.list([...entities, ...items('entities.merge_all_items')]),
    };
}
