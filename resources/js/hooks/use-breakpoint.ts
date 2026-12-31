import { useEffect, useSyncExternalStore } from 'react';

const computer = () => window.matchMedia('(min-width: 64rem)');

function subscribe(onChange: () => void) {
    const query = computer();
    query.addEventListener('change', onChange);

    return () => query.removeEventListener('change', onChange);
}

/** Whether the window has the layout of a computer. Prefer `lg:` when CSS is enough. */
export function useIsComputer() {
    return useSyncExternalStore(
        subscribe,
        () => computer().matches,
        () => true,
    );
}

/** Calls back when the window switches between the layout of a phone and the one of a computer. */
export function useBreakpointChange(onChange: () => void) {
    useEffect(() => subscribe(onChange));
}
