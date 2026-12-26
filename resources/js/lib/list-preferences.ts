import { putJson } from '@/lib/fetch-json';
import type { ListDisplay } from '@/types';

/** What each user chose last on a list, on its way to the server, beside the visits. */

/** The last choice being saved: another waits for it, so that the last one stays. */
let saving: Promise<unknown> = Promise.resolve();

/** Saves a choice. The list already shows it if this fails: only the next visits would miss it. */
export function savePreference(address: string, choice: object): void {
    const save = () => putJson(address, choice).catch(() => undefined);

    saving = saving.then(save);
}

const displays = new Map<string, ListDisplay>();
const listeners = new Set<() => void>();

export function onDisplayChange(listener: () => void): () => void {
    listeners.add(listener);

    return () => listeners.delete(listener);
}

/**
 * How the user chose to see a list since the application was loaded, if they did: **Back** and **Forward** show a page
 * as it was, without asking the server. `itemType` is the id of the type of the list, unless it has every item.
 */
export function chosenDisplay(user: number, itemType: string | null): ListDisplay | undefined {
    return displays.get(`${user}:${itemType ?? 'all'}`);
}

/** Shows a list another way, and remembers it. */
export function chooseDisplay(user: number, itemType: string | null, display: ListDisplay): void {
    displays.set(`${user}:${itemType ?? 'all'}`, display);
    for (const listener of listeners) listener();
    savePreference('/list-display', { ...(itemType && { item_type_id: itemType }), display });
}
