import { hasValue, type Values } from '@/lib/item-header';
import type { ItemLayout, LinkValue, PropertyKind, PropertyRules } from '@/types';

/**
 * Where a card shows its properties, under its header, from the layout of its type: the rules shared by the Layout
 * step, its preview and the cards of My collection. Properties are referenced by a key that the caller chooses (an id,
 * or a row's key in a form). Every property is in exactly one place: an area of the card, or Available properties,
 * which is every property in no area, in the type's order.
 */

/** The properties in each area of a card, by the area's name: an item's card has three, an entity's a single one. */
export type Areas = Record<string, string[]>;

/** A property as the Layout step and its preview show it. */
export type LayoutProperty = {
    key: string;
    label: string;
    kind: PropertyKind;
    entity_type_id?: string | null;
    link_value?: LinkValue | null;
    rules?: PropertyRules | null;
};

/** The lists of the Layout step: Available properties, then the card's areas. */
export type Board = { available: string[] } & Areas;

export function emptyLayout(): ItemLayout {
    return { left: [], right: [], wide: [] };
}

/** The layout with each area's keys changed by `change`. */
function eachArea<T extends Areas>(layout: T, change: (keys: string[]) => string[]): T {
    return Object.fromEntries(Object.entries(layout).map(([area, keys]) => [area, change(keys)])) as T;
}

/** Available properties: the keys in no area, in their order, `keys` being the type's properties in their order. */
export function availableProperties(keys: string[], layout: Areas | null): string[] {
    const placed = new Set(Object.values(layout ?? {}).flat());

    return keys.filter((key) => !placed.has(key));
}

/** The layout without the properties that are gone from `keys`, as the server drops a deleted property. */
export function keepProperties<T extends Areas>(layout: T, keys: string[]): T {
    const kept = new Set(keys);

    return eachArea(layout, (area) => area.filter((key) => kept.has(key)));
}

export function boardOf(keys: string[], layout: Areas): Board {
    return { available: availableProperties(keys, layout), ...layout };
}

/**
 * The board once a drag has moved a property, with Available properties back in the type's order: a property dropped
 * there takes its place in that order, wherever it was dropped.
 */
export function settleBoard(board: Board, keys: string[]): Board {
    const { available: _available, ...layout } = board;

    return boardOf(keys, layout);
}

/** The properties of an area that its card shows: those with a value, in the area's order. */
export function shownProperties(keys: string[], values: Values): string[] {
    return keys.filter((key) => hasValue(values, key));
}

/** The properties each area of an item's card shows. */
export function cardAreas(layout: ItemLayout | null, values: Values): ItemLayout {
    return eachArea(layout ?? emptyLayout(), (keys) => shownProperties(keys, values));
}

/** The layout as the server expects it: each property by its slug, without the keys that are gone. */
export function layoutFields<T extends Areas>(layout: T, properties: { key: string; slug: string }[]): T {
    const slugs = new Map(properties.map(({ key, slug }) => [key, slug]));

    return eachArea(layout, (keys) => keys.flatMap((key) => slugs.get(key) ?? []));
}
