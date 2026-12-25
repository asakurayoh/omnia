import { useEffect } from 'react';

const deleted = new Set<string>();

/** Remembers items or entities just deleted, by their ids, for the pages of the history that still have them. */
export function rememberDeleted(ids: string[]) {
    for (const id of ids) deleted.add(id);
}

/** Whether one of `shown` was deleted since the application was loaded. */
export function hasDeleted(shown: string[]): boolean {
    return shown.some((id) => deleted.has(id));
}

/**
 * Calls `leave` when the page shows an item or an entity that was deleted since: **Back** and **Forward** show a page
 * as it was, without asking the server, and everything about it would then lead to an error.
 */
export function useDeletedRecords(shown: string[], leave: () => void) {
    const isPast = hasDeleted(shown);

    useEffect(() => {
        if (isPast) leave();
        // Once is enough, whatever else changes on the page meanwhile.
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, [isPast]);
}
