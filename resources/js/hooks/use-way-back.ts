import { useSyncExternalStore } from 'react';

import { rememberedList, wayBack } from '@/lib/way-back';

type List = { href: string; label: string };

/** The list that the page of a record, at `path`, goes back to: the one of `lists` it was opened from, or the last. */
export function useWayBack(path: string, lists: [List, ...List[]]): List {
    const address = useSyncExternalStore(
        () => () => {},
        () => rememberedList(path),
        () => '',
    );

    return wayBack(lists, address);
}
