import { isGallery } from '@/lib/galleries';
import { readLink, type StoredValues } from '@/lib/item-values';
import { forgetKeys } from '@/lib/tab-storage';
import type { ItemType, Property, StoredLink } from '@/types';

/** The most items that one action takes, like `MOST_AT_ONCE` in `src/models/item.rs`. */
export const mostSelected = 500;

/** What the page knows of a selected item, which can be on another of its pages. */
export type SelectedItem = {
    id: string;
    item_type_id: string;
    title: string | null;
    /** The entities it links to, by property id. */
    links: Record<string, StoredLink[]>;
    /** The items that lose a link when it's deleted, by id. */
    linked_by: string[];
};

const prefix = 'omnia.selection.';
const listeners = new Set<() => void>();

function changed() {
    for (const listener of listeners) listener();
}

/** Where a user's selection on a list is kept: `list` is the id of an item type, or `all`. */
export function selectionKey(user: number, list: string): string {
    return `${prefix}${user}.${list}`;
}

export function onSelectionChange(listener: () => void): () => void {
    listeners.add(listener);

    return () => listeners.delete(listener);
}

/** The ids selected on a list, as the text that keeps them, or `null` while nothing is being selected there. */
export function storedSelection(key: string): string | null {
    return window.sessionStorage.getItem(key);
}

/** Keeps the ids for as long as the tab is open; `null` ends the selection. */
export function storeSelection(key: string, ids: string[] | null) {
    if (ids) window.sessionStorage.setItem(key, JSON.stringify(ids));
    else window.sessionStorage.removeItem(key);
    changed();
}

/** Ends the selection of every list, for whoever signs in next in this tab. */
export function forgetSelections() {
    if (forgetKeys(prefix)) changed();
}

/**
 * The selection once **Select all** is clicked, `matches` being the items of every page: with them all or, when they
 * already were, without them. `null` when that would be more than an action takes.
 */
export function withMatches(ids: string[], matches: string[]): string[] | null {
    const selected = new Set(ids);
    if (matches.every((id) => selected.has(id))) {
        const removed = new Set(matches);

        return ids.filter((id) => !removed.has(id));
    }
    const all = [...new Set([...ids, ...matches])];

    return all.length > mostSelected ? null : all;
}

/**
 * The properties that several items can get the same value of: not a gallery, whose images are each item's own, nor the
 * links to other items.
 */
export function bulkEditable(properties: Property[]): Property[] {
    return properties.filter(({ kind }) => kind !== 'gallery' && kind !== 'item');
}

/**
 * The shared properties that every one of `types` uses, under their shared id, in the order of the first type. One is
 * required as soon as a type requires it.
 */
export function commonProperties(types: Pick<ItemType, 'properties'>[]): Property[] {
    const [first, ...others] = types;
    if (!first) return [];

    return first.properties.flatMap((property) => {
        const { shared_property_id: shared } = property;
        if (!shared) return [];
        const copies = others.map(({ properties }) =>
            properties.find(({ shared_property_id }) => shared_property_id === shared),
        );
        if (copies.includes(undefined)) return [];

        return [{ ...property, id: shared, required: property.required || copies.some((copy) => copy?.required) }];
    });
}

/** The selected items that already have every one of `added`, which adding leaves as they are. */
export function alreadyLinked(
    items: SelectedItem[],
    types: Map<string, Pick<ItemType, 'properties'>>,
    property: string,
    added: StoredValues[string],
): SelectedItem[] {
    if (!Array.isArray(added) || isGallery(added) || added.length === 0) return [];
    const textOf = (link: StoredLink) => {
        const { entity, value } = readLink(link);

        return JSON.stringify([entity, value ?? null]);
    };

    return items.filter((item) => {
        const own = types
            .get(item.item_type_id)
            ?.properties.find(({ id, shared_property_id }) => id === property || shared_property_id === property);
        const linked = new Set((item.links[own?.id ?? ''] ?? []).map(textOf));

        return added.every((link) => linked.has(textOf(link)));
    });
}
