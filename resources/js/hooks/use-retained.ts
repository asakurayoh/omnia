import { useState } from 'react';

/** The last value that wasn't null, so a dialog keeps its content while it animates closed. */
export function useRetained<T>(value: T | null): T | null {
    const [retained, setRetained] = useState(value);

    if (value !== null && value !== retained) {
        setRetained(value);
    }

    return value ?? retained;
}
