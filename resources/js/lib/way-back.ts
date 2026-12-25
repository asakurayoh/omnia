/**
 * The way back from the page of an item or an entity to the list it was opened from, with the filters, the order and
 * the page of its address. The tab keeps that address by the path of the record's page, whose own address only has the
 * id.
 */

import { forgetKeys } from '@/lib/tab-storage';

const prefix = 'omnia.way-back.';

/**
 * Forgets every list when this load of the application is a `navigate`, neither a reload nor a step in the history: an
 * address that was typed, or a bookmark, comes from no list, even one that this tab came from before.
 */
export function forgetListsOnArrival() {
    const [visit] = window.performance.getEntriesByType('navigation') as PerformanceNavigationTiming[];
    if (visit?.type === 'navigate') forgetKeys(prefix);
}

if (typeof window !== 'undefined') forgetListsOnArrival();

/** Keeps the address that the page at `path` is opened from, a list or not: only `wayBack` tells. */
export function rememberList(path: string, address: string) {
    window.sessionStorage.setItem(prefix + path, address);
}

/** The address of the list that the page at `path` was opened from, in this tab or in the one whose link opened it. */
export function rememberedList(path: string): string {
    const { origin } = window.location;
    const { referrer } = document;

    return (
        window.sessionStorage.getItem(prefix + path) ??
        (referrer.startsWith(`${origin}/`) ? referrer.slice(origin.length) : '')
    );
}

/** Only tells an address of this application from any other. */
const here = 'https://here.invalid';

/**
 * The way back to one of `lists`, by its `address`, or to the last of them when it's the address of none. The server
 * checks the address again before it redirects there, in `src/support/way_back.rs`.
 */
export function wayBack<T extends { href: string }>(lists: [T, ...T[]], address: string): T {
    const url = address && URL.canParse(address, here) ? new URL(address, here) : undefined;
    const list = url?.origin === here && lists.find(({ href }) => href === url.pathname);

    return list && url ? { ...list, href: url.pathname + url.search } : lists[lists.length - 1];
}
