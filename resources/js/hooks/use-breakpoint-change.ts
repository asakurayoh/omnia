import { useEffect } from 'react';

/** Calls back when the window switches between the layout of a phone and the one of a computer. */
export function useBreakpointChange(onChange: () => void) {
    useEffect(() => {
        const computer = window.matchMedia('(min-width: 64rem)');
        computer.addEventListener('change', onChange);

        return () => computer.removeEventListener('change', onChange);
    });
}
