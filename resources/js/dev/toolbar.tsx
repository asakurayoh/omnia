import { createRoot } from 'react-dom/client';

import { DeveloperToolbar } from '@/dev/developer-toolbar';

/** The entry point that `app.html` adds in the `local` environment only. Its own React root works on every page. */
const host = document.createElement('div');
// `aria-live` keeps an open dialog from hiding the toolbar from screen readers, and `off` announces nothing.
host.setAttribute('aria-live', 'off');
host.style.pointerEvents = 'auto';
const root = document.createElement('div');
host.append(root);
document.body.append(host);

// An open dialog listens to the document, to close or to take the focus back when people leave it. The toolbar isn't
// part of the page, so the dialog must not notice it.
for (const event of ['pointerdown', 'mousedown', 'touchstart', 'focusin', 'wheel', 'touchmove']) {
    host.addEventListener(event, (event) => event.stopPropagation());
}
window.addEventListener(
    'focusout',
    (event) => {
        if (event.relatedTarget instanceof Node && host.contains(event.relatedTarget)) event.stopPropagation();
    },
    { capture: true },
);

window.addEventListener(
    'keydown',
    (event) => {
        // Escape closes the toolbar only: a dialog leaves alone a key that was already handled.
        if (event.key === 'Escape' && event.target instanceof Node && host.contains(event.target)) {
            event.preventDefault();
        }
    },
    { capture: true },
);

createRoot(root).render(<DeveloperToolbar />);
