import type { FieldChoices } from '@/lib/entity-fields';
import { type CardValues, hasValue, keepFields } from '@/lib/item-header';
import { sidesOf } from '@/lib/item-links';
import { slugsByKey } from '@/lib/slug';
import type {
    EntityField,
    ItemAreas,
    ItemLayout,
    LinkedItemTypes,
    LinkValue,
    PropertyKind,
    PropertyRules,
} from '@/types';

/**
 * Where a card shows its properties, under its header, from the layout of its type: the rules shared by the Layout
 * step, its preview and the cards of My collection. Properties are referenced by a key that the caller chooses (an id,
 * or a row's key in a form). Every property is in exactly one place: an area of the card, or Available properties,
 * which is every property in no area, in the type's order.
 */

/** The properties in each area of a card, by the area's name: an item's card has three, an entity's a single one. */
export type Areas = Record<string, string[]>;

/**
 * What a card shows of the entities of its properties, by the property's key: their titles for one that isn't there.
 */
export type CardFields = Record<string, EntityField[]>;

/** A layout as the Layout step edits it, whatever the areas of its card. */
export type Layout = { areas: Areas; fields: CardFields };

/** A property as the Layout step and its preview show it. */
export type LayoutProperty = {
    key: string;
    slug: string;
    label: string;
    kind: PropertyKind;
    entity_type_id?: string | null;
    link_value?: LinkValue | null;
    linked_item_types?: LinkedItemTypes | null;
    other_label?: string | null;
    rules?: PropertyRules | null;
};

/** The lists of the Layout step: Available properties, then the card's areas. */
export type Board = { available: string[] } & Areas;

export function emptyAreas(): ItemAreas {
    return { left: [], right: [], wide: [] };
}

/** The layout of an item type as the Layout step edits it. */
export function editableLayout({ fields, ...areas }: ItemLayout): Layout {
    return { areas, fields };
}

/** The areas with the keys of each changed by `change`. */
function eachArea<T extends Areas>(areas: T, change: (keys: string[]) => string[]): T {
    return Object.fromEntries(Object.entries(areas).map(([area, keys]) => [area, change(keys)])) as T;
}

/**
 * Whether a property of this kind fits in an area of a card: a gallery needs the width of the card, so a column doesn't
 * take it, as the server refuses.
 */
export function fitsArea(area: string, kind: PropertyKind): boolean {
    return kind !== 'gallery' || (area !== 'left' && area !== 'right');
}

/**
 * Where an arrow key takes a property of this kind from the list it's in, by the `moves` of its family: past the lists
 * where it doesn't fit, to those that the same key leads to from them.
 */
export function reachable(
    moves: Record<string, Partial<Record<string, string[]>>>,
    from: string,
    arrow: string,
    kind: PropertyKind,
): string[] {
    return [
        ...new Set(
            (moves[from]?.[arrow] ?? []).flatMap((place) =>
                fitsArea(place, kind) ? [place] : reachable(withoutPlace(moves, from), place, arrow, kind),
            ),
        ),
    ];
}

/** The moves without those that lead back to `place`. */
function withoutPlace(
    moves: Record<string, Partial<Record<string, string[]>>>,
    place: string,
): Record<string, Partial<Record<string, string[]>>> {
    return Object.fromEntries(Object.entries(moves).filter(([from]) => from !== place));
}

/** Available properties: the keys in no area, in their order, `keys` being the type's properties in their order. */
export function availableProperties(keys: string[], areas: Areas): string[] {
    const placed = placedProperties(areas);

    return keys.filter((key) => !placed.has(key));
}

function placedProperties(areas: Areas): Set<string> {
    return new Set(Object.values(areas).flat());
}

/** `all` with the fields of the property `key`, which isn't there without any. */
export function withFields(all: CardFields, key: string, fields: EntityField[]): CardFields {
    const { [key]: _replaced, ...others } = all;

    return fields.length > 0 ? { ...others, [key]: fields } : others;
}

/**
 * The layout without the properties that are gone from `properties`, those whose new kind doesn't fit in their area,
 * nor the fields that a property no longer offers, as the server drops them.
 */
export function keepLayout(
    { areas, fields }: Layout,
    properties: Pick<LayoutProperty, 'key' | 'kind' | 'entity_type_id'>[],
    choices: FieldChoices,
): Layout {
    const byKey = new Map(properties.map((property) => [property.key, property]));

    return {
        areas: Object.fromEntries(
            Object.entries(areas).map(([area, keys]) => [
                area,
                keys.filter((key) => {
                    const property = byKey.get(key);

                    return property && fitsArea(area, property.kind);
                }),
            ]),
        ),
        fields: Object.entries(fields).reduce<CardFields>(
            (kept, [key, chosen]) => withFields(kept, key, keepFields(chosen, byKey.get(key), choices)),
            {},
        ),
    };
}

export function boardOf(keys: string[], areas: Areas): Board {
    return { available: availableProperties(keys, areas), ...areas };
}

/**
 * The board once a drag has moved a property, with Available properties back in the type's order: a property dropped
 * there takes its place in that order, wherever it was dropped.
 */
export function settleBoard(board: Board, keys: string[]): Board {
    const { available: _available, ...areas } = board;

    return boardOf(keys, areas);
}

/**
 * The properties of an area that its card shows: those with a value, in the area's order, each with its other side
 * right after it.
 */
export function shownProperties(keys: string[], values: CardValues): string[] {
    return keys.flatMap(sidesOf).filter((key) => hasValue(values, key));
}

/** The properties each area of an item's card shows. */
export function cardAreas(areas: ItemAreas | null, values: CardValues): ItemAreas {
    const { left, right, wide } = areas ?? emptyAreas();

    return eachArea({ left, right, wide }, (keys) => shownProperties(keys, values));
}

/**
 * The layout as the server expects it: each property by its slug, without the keys that are gone, nor the fields of a
 * property that isn't on the card.
 */
export function layoutFields({ areas, fields }: Layout, properties: { key: string; slug: string }[]): Layout {
    const slugs = slugsByKey(properties);
    const placed = placedProperties(areas);

    return {
        areas: eachArea(areas, (keys) => keys.flatMap((key) => slugs.get(key) ?? [])),
        fields: Object.fromEntries(
            Object.entries(fields).flatMap(([key, chosen]) => {
                const slug = slugs.get(key);

                return slug !== undefined && placed.has(key) ? [[slug, chosen]] : [];
            }),
        ),
    };
}
