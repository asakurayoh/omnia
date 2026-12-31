import { useEffect, useState } from 'react';

const KEY = 'developer-toolbar';

/** Tests that drive a browser don't expect the toolbar, unless they ask for it with `?developer-toolbar`. */
function isVisibleAtFirst() {
    if (new URLSearchParams(window.location.search).has(KEY)) {
        sessionStorage.setItem(KEY, 'shown');
    }
    const choice = sessionStorage.getItem(KEY);

    return choice ? choice === 'shown' : !navigator.webdriver;
}

/** Whether the toolbar shows, for the session of the browser. Alt+Shift+D hides it or brings it back. */
export function useVisibility() {
    const [visible, setVisible] = useState(isVisibleAtFirst);

    const change = (visible: boolean) => {
        sessionStorage.setItem(KEY, visible ? 'shown' : 'hidden');
        setVisible(visible);
    };

    useEffect(() => {
        const onKeyDown = (event: KeyboardEvent) => {
            // The letter depends on the system once Alt is pressed, but not the code of the key.
            if (event.altKey && event.shiftKey && event.code === 'KeyD') {
                event.preventDefault();
                change(!visible);
            }
        };
        window.addEventListener('keydown', onKeyDown);

        return () => window.removeEventListener('keydown', onKeyDown);
    }, [visible]);

    return { visible, hide: () => change(false) };
}
