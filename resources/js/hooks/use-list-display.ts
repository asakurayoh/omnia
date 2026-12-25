import { usePage } from '@inertiajs/react';
import { useSyncExternalStore } from 'react';

import { chooseDisplay, chosenDisplay, onDisplayChange } from '@/lib/list-preferences';
import type { ListDisplay, SharedProps } from '@/types';

/** How the user sees a list of items, `remembered` by the server until they choose, and what changes it. */
export function useListDisplay(
    itemType: string | null,
    remembered: ListDisplay,
): [ListDisplay, (display: ListDisplay) => void] {
    const user = usePage<SharedProps>().props.auth.user?.id ?? 0;
    const chosen = useSyncExternalStore(
        onDisplayChange,
        () => chosenDisplay(user, itemType),
        () => undefined,
    );

    return [chosen ?? remembered, (display) => chooseDisplay(user, itemType, display)];
}
