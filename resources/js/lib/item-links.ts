import type { Translate } from '@/lib/i18n';
import { joinEntities, type Segment, untitled } from '@/lib/item-header';
import type { LinkedItem, LinkedItemTypes, Property } from '@/types';

/**
 * The links of an item to the user's other items. A two-way property with two labels has two fields, always together:
 * its own, under its key, and the other side, under `otherSide` of its key, in the values, the errors and the log
 * alike, as the server names them (`LinkField`, in `src/models/item_link.rs`).
 */

/** Items by id. */
export type LinkedItems = Record<string, LinkedItem>;

/** The key of the other side of a two-way property. */
export function otherSide(property: string): string {
    return `${property}.other`;
}

/** The key of the property itself, from that of either side. */
export function propertyOf(side: string): string {
    return side.replace(/\.other$/, '');
}

/** The keys of the fields of a property; the second one has a value only when the property has another label. */
export function sidesOf(property: string): string[] {
    return [property, otherSide(property)];
}

/** The properties with the other side of each two-way one that has another label right after it, as one of its own. */
export function withSides<T extends Pick<Property, 'id' | 'label' | 'other_label'>>(properties: T[]): T[] {
    return properties.flatMap((property) =>
        property.other_label
            ? [property, { ...property, id: otherSide(property.id), label: property.other_label }]
            : [property],
    );
}

/** What a card calls each property, the other sides included. */
export function labelsById(properties: Pick<Property, 'id' | 'label' | 'other_label'>[]): Map<string, string> {
    return new Map(withSides(properties).map(({ id, label }) => [id, label]));
}

/** Whether each item that the property links to says its type: when it can be of several. */
export function showsItemTypes({ linked_item_types: types }: Pick<Property, 'linked_item_types'>): boolean {
    return types === 'all' || (types?.length ?? 0) > 1;
}

/** The title of an item, or “Untitled book”. */
export function linkedItemName(item: LinkedItem | undefined, t: Translate): string {
    return item?.title ?? untitled(item?.singular ?? '', t);
}

/** The type of an item after its title, smaller and paler, outside the link: “· Book”. */
export function typeSuffix(singular: string): Segment {
    // On a narrow card, the dot stays with it.
    return { text: ` ·\u00a0${singular}`, secondary: true };
}

/** The items of a property as a card shows them, separated by commas, each a link to its page: “Dune · Book”. */
export function itemSegments(
    ids: string[],
    property: Pick<Property, 'linked_item_types'>,
    itemOf: (id: string) => LinkedItem | undefined,
    t: Translate,
): Segment[] {
    return joinEntities(
        ids.map((id) => {
            const item = itemOf(id);
            const title = { text: linkedItemName(item, t), secondary: false, item: id };

            return item && showsItemTypes(property) ? [title, typeSuffix(item.singular)] : [title];
        }),
        false,
    );
}

/** Whether a property links to the items of this type and of no other. */
export function linksOnlyTo({ linked_item_types: types }: Pick<Property, 'linked_item_types'>, type: string): boolean {
    return Array.isArray(types) && types.length === 1 && types[0] === type;
}

/** The other types with such a property, which would then link to nothing. */
export function typesLinkingOnlyTo<T extends { id: string; properties: Pick<Property, 'linked_item_types'>[] }>(
    types: T[],
    type: string,
): T[] {
    return types.filter(({ id, properties }) => id !== type && properties.some((one) => linksOnlyTo(one, type)));
}

/** The types that a property linked to and that it no longer does, among those of `used`. */
export function typesLeftOut(
    before: LinkedItemTypes | null | undefined,
    after: LinkedItemTypes | null | undefined,
    used: string[],
): string[] {
    const has = (types: LinkedItemTypes | null | undefined, type: string) => types === 'all' || !!types?.includes(type);

    return used.filter((type) => has(before, type) && !has(after, type));
}

/** The items that lose a link when `deleted` are, which aren't among them. */
export function losingLinks(deleted: { id: string; linked_by?: string[] }[]): number {
    const gone = new Set(deleted.map(({ id }) => id));

    return new Set(deleted.flatMap(({ linked_by = [] }) => linked_by).filter((id) => !gone.has(id))).size;
}
