import { router, usePage } from '@inertiajs/react';
import { useEffect, useRef } from 'react';

import { pathOf } from '@/lib/navigation';

/** How long typing pauses before its filter applies. */
const typingPause = 300;

type Query = NonNullable<Parameters<typeof router.get>[1]>;

type Options = {
    /** Whether it waits for a pause, as another change may follow at once. */
    typing?: boolean;
    /** Called once the page is there, or won't come, since another visit replaced this one. */
    onFinish?: () => void;
};

/**
 * Asks for the page again with other filters, from its first page: at once, or after a short pause while typing. They
 * stay in the address, so that a filtered list can be bookmarked or shared.
 */
export function useFilterVisit(): (filters: Query, options?: Options) => void {
    const path = pathOf(usePage().url);
    const waiting = useRef<{ timer: number; onFinish?: () => void }>(undefined);

    const forget = () => {
        const { timer, onFinish } = waiting.current ?? {};
        waiting.current = undefined;
        window.clearTimeout(timer);
        onFinish?.();
    };

    // Leaving the page, or saving something on it, comes before what was being typed.
    useEffect(() => {
        const stop = router.on('before', forget);

        return () => {
            stop();
            forget();
        };
    }, []);

    return (filters, { typing, onFinish }: Options = {}) => {
        const visit = () => {
            waiting.current = undefined;
            router.get(path, filters, { preserveState: true, preserveScroll: true, replace: true, onFinish });
        };
        forget();
        if (typing) waiting.current = { timer: window.setTimeout(visit, typingPause), onFinish };
        else visit();
    };
}
