import { useEffect } from 'react';

/**
 * While `dragging`, Escape cancels the drag and only the drag. dnd-kit still cancels it, but the key is marked as
 * handled before anything else sees it, so the dialog around the drag, which closes on an Escape nobody has handled,
 * stays open. The other keys, like a keyboard drag's arrows, go through.
 */
export function useEscapeCancelsDrag(dragging: boolean) {
    useEffect(() => {
        if (!dragging) return;

        const keep = (event: KeyboardEvent) => {
            if (event.key === 'Escape') event.preventDefault();
        };
        window.addEventListener('keydown', keep, true);

        return () => window.removeEventListener('keydown', keep, true);
    }, [dragging]);
}
