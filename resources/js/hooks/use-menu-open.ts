import { type Key, useState } from 'react';

/**
 * Whether a menu of a layout is open. It closes once another page shows, since the layout, and so the menu, stays
 * mounted: with the browser's Back button, nothing was chosen in the menu to close it. `pageKey` is the key Inertia
 * gives the page: a visit that keeps the page's state, like a filter or the theme, keeps the key, and the menu open.
 */
export function useMenuOpen(pageKey: Key | null): [boolean, (open: boolean) => void] {
    const [open, setOpen] = useState(false);
    const [shownKey, setShownKey] = useState(pageKey);

    if (pageKey !== shownKey) {
        setShownKey(pageKey);
        setOpen(false);
    }

    return [open, setOpen];
}
