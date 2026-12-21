import { hasValue, type Values } from '@/lib/item-header';
import type { ItemLayout, PropertyKind } from '@/types';

/**
 * Where an item's card shows its properties, under its header, from the layout of its type: the rules shared by the
 * Layout step, its preview and the cards of My collection. Properties are referenced by a key that the caller chooses
 * (an id, or a row's key in a form). Every property is in exactly one place: an area of the card, or Available
 * properties, which is every property in no area, in the type's order.
 */

/** A property as the Layout step and its preview show it. */
export type LayoutProperty = { key: string; label: string; kind: PropertyKind };

/** The lists of the Layout step: Available properties, then the card's areas. */
export type Board = { available: string[] } & ItemLayout;

export function emptyLayout(): ItemLayout {
    return { left: [], right: [], wide: [] };
}

/** The layout with each area's keys changed by `change`. */
function eachArea(layout: ItemLayout, change: (keys: string[]) => string[]): ItemLayout {
    return { left: change(layout.left), right: change(layout.right), wide: change(layout.wide) };
}

function placedProperties(layout: ItemLayout | null): Set<string> {
    return new Set(layout ? [...layout.left, ...layout.right, ...layout.wide] : []);
}

/** Available properties: the keys in no area, in their order, `keys` being the type's properties in their order. */
export function availableProperties(keys: string[], layout: ItemLayout | null): string[] {
    const placed = placedProperties(layout);

    return keys.filter((key) => !placed.has(key));
}

/** The layout without the properties that are gone from `keys`, as the server drops a deleted property. */
export function keepProperties(layout: ItemLayout, keys: string[]): ItemLayout {
    const kept = new Set(keys);

    return eachArea(layout, (area) => area.filter((key) => kept.has(key)));
}

export function boardOf(keys: string[], layout: ItemLayout): Board {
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

/** The properties each area of a card shows: those with a value, in the area's order. */
export function cardAreas(layout: ItemLayout | null, values: Values): ItemLayout {
    return layout ? eachArea(layout, (keys) => keys.filter((key) => hasValue(values, key))) : emptyLayout();
}

/** The layout as the server expects it: each property by its slug, without the keys that are gone. */
export function layoutFields(layout: ItemLayout, properties: { key: string; slug: string }[]): ItemLayout {
    const slugs = new Map(properties.map(({ key, slug }) => [key, slug]));

    return eachArea(layout, (keys) => keys.flatMap((key) => slugs.get(key) ?? []));
}
