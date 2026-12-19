import { useEffect, useState } from 'react';

/** Whether `active` is on, held for at least `ms` once it turns on, so a quick request doesn't just flash a spinner. */
export function useMinimumDuration(active: boolean, ms: number): boolean {
    const [holding, setHolding] = useState(false);

    if (active && !holding) {
        setHolding(true);
    }

    useEffect(() => {
        if (!holding) {
            return;
        }

        const timer = setTimeout(() => setHolding(false), ms);

        return () => clearTimeout(timer);
    }, [holding, ms]);

    return active || holding;
}
