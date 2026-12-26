import { usePage } from '@inertiajs/react';
import { toast } from '@ui-sdk/react/toast';
import { useEffect, useRef, useState, useSyncExternalStore } from 'react';

import { fetchJson, postJson } from '@/lib/fetch-json';
import { useTranslation } from '@/lib/i18n';
import {
    mostSelected,
    onSelectionChange,
    type SelectedItem,
    selectionKey,
    storedSelection,
    storeSelection,
    withMatches,
} from '@/lib/item-selection';
import type { SharedProps } from '@/types';

export type ItemSelection = {
    /** Whether the user is selecting items on this list. */
    active: boolean;
    ids: string[];
    /** Those of `ids` that the page knows, in the order they were selected. */
    items: SelectedItem[];
    /** Whether the page knows them all, so that an action can say what it does. */
    ready: boolean;
    /** How many items match the filters, on every page. */
    total: number;
    start: () => void;
    /** Ends the selection, and empties it. */
    stop: () => void;
    toggle: (id: string) => void;
    /** Adds every item that matches the filters or, once they are all selected, removes them. */
    toggleAll: () => void;
};

function selectedNow(key: string): string[] | null {
    const stored = storedSelection(key);

    return stored ? JSON.parse(stored) : null;
}

function abortable() {
    const controller = new AbortController();

    return { signal: controller.signal, abort: () => controller.abort() };
}

/**
 * The items selected on a list, which the tab keeps: `itemType` is the id of its type, unless it has every item. `shown`
 * are the items of the page; the server names the others, and those it doesn't know any more leave the selection.
 */
export function useItemSelection(itemType: string | null, shown: SelectedItem[], total: number): ItemSelection {
    const t = useTranslation();
    const { props, url } = usePage<SharedProps>();
    const list = itemType ?? 'all';
    const key = selectionKey(props.auth.user?.id ?? 0, list);
    const stored = useSyncExternalStore(
        onSelectionChange,
        () => storedSelection(key),
        () => null,
    );
    const ids: string[] = stored ? JSON.parse(stored) : [];
    const [named, setNamed] = useState<Map<string, SelectedItem>>(new Map());
    const known = new Map([...named, ...shown.map((item) => [item.id, item] as const)]);
    const items = ids.flatMap((id) => known.get(id) ?? []);
    const ready = items.length === ids.length;
    const selectingAll = useRef<() => void>(undefined);

    /** Asks the server for the selected items, on other pages too. Those it no longer has leave the selection. */
    const load = async (signal: AbortSignal) => {
        const asked = selectedNow(key) ?? [];
        if (asked.length === 0) return;
        const found = await postJson<SelectedItem[]>('/items/selection', { ids: asked }, signal);
        const byId = new Map(found.map((item) => [item.id, item]));
        setNamed((named) => new Map([...named, ...byId]));
        // Others may have been selected meanwhile, or the selection ended.
        const now = selectedNow(key);
        const gone = new Set(asked.filter((id) => !byId.has(id)));
        if (now && gone.size > 0) {
            storeSelection(
                key,
                now.filter((id) => !gone.has(id)),
            );
        }
    };
    const failed = (signal: AbortSignal) => {
        if (!signal.aborted) toast.error(t('errors.unexpected'));
    };

    // Each time the page comes back, since what it did may have renamed or deleted some; `props` is then another one.
    useEffect(() => {
        const { signal, abort } = abortable();
        load(signal).catch(() => failed(signal));

        return abort;
        // `load` only depends on the list.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [key, props]);

    useEffect(() => () => selectingAll.current?.(), [key, url]);

    const refuse = () => toast.error(t('errors.too_many_items', { max: mostSelected }));

    const toggle = (id: string) => {
        if (ids.includes(id))
            storeSelection(
                key,
                ids.filter((selected) => selected !== id),
            );
        else if (ids.length >= mostSelected) refuse();
        else {
            const item = shown.find((item) => item.id === id);
            if (item) setNamed((named) => new Map(named).set(id, item));
            storeSelection(key, [...ids, id]);
        }
    };

    const toggleAll = async () => {
        if (total > mostSelected) return refuse();
        const query = new URLSearchParams(url.split('?')[1]?.split('#')[0]);
        query.set('list', list);
        const { signal, abort } = abortable();
        selectingAll.current?.();
        selectingAll.current = abort;
        try {
            const matches = await fetchJson<string[]>(`/items/selection?${query}`, signal);
            const now = selectedNow(key);
            if (!now) return;
            const all = withMatches(now, matches);
            if (!all) return refuse();
            storeSelection(key, all);
            await load(signal);
        } catch {
            failed(signal);
        }
    };

    return {
        active: stored !== null,
        ids,
        items,
        ready,
        total,
        start: () => storeSelection(key, []),
        stop: () => storeSelection(key, null),
        toggle,
        toggleAll: () => void toggleAll(),
    };
}
