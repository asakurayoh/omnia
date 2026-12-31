import { router } from '@inertiajs/react';

import { focusContent } from '@/lib/focus';

/** Long enough for Inertia to update the title, and for a panel that closes to give the focus back to its button. */
const DELAY = 100;

/** Announces each new page to screen readers and gives it the focus, as the browser does when it loads a page. */
export function announcePageChanges(): () => void {
    const announcer = document.createElement('div');
    announcer.setAttribute('aria-live', 'polite');
    announcer.className = 'sr-only';
    document.body.append(announcer);

    let current: string | undefined;
    let timer: number | undefined;
    let pressed: Element | null = null;

    function arrive({ detail: { page } }: { detail: { page: { component: string; url: string } } }) {
        const { pathname } = new URL(page.url, window.location.origin);
        const next = `${page.component} ${pathname}`;
        const isNew = current !== undefined && next !== current;
        current = next;

        if (isNew) {
            // Emptied first, or a page with the same title as the last one would stay silent.
            announcer.textContent = '';
            window.clearTimeout(timer);
            timer = window.setTimeout(() => {
                focusNewPage(pressed);
                announcer.textContent = document.title;
            }, DELAY);
        }
    }

    // `navigate` misses an error page at the same address, and `success` misses the Back and Forward buttons.
    const removeListeners = [
        router.on('navigate', arrive),
        router.on('success', arrive),
        router.on('start', ({ detail: { visit } }) => {
            // Requests in the background, like deferred props, can start once the new page is there.
            if (!visit.async && !visit.prefetch) {
                pressed = document.activeElement;
            }
        }),
    ];

    return () => {
        removeListeners.forEach((remove) => remove());
        window.clearTimeout(timer);
        announcer.remove();
    };
}

function focusNewPage(pressed: Element | null) {
    const content = document.querySelector('main');
    const focused = document.activeElement;

    // A field of the new page may already have the focus. The button of a form can also stay from the last page.
    if (focused === pressed || !content?.contains(focused)) {
        focusContent();
    }
}
