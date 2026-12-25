import { useEffect, useRef } from 'react';

/** Whether what is being dragged comes from the page itself: browsers also give a file for one of its images. */
export function usePageDrag() {
    const isFromPage = useRef(false);

    useEffect(() => {
        const start = () => {
            isFromPage.current = true;
        };
        const end = () => {
            isFromPage.current = false;
        };
        window.addEventListener('dragstart', start);
        window.addEventListener('dragend', end);
        window.addEventListener('drop', end);

        return () => {
            window.removeEventListener('dragstart', start);
            window.removeEventListener('dragend', end);
            window.removeEventListener('drop', end);
        };
    }, []);

    return isFromPage;
}
