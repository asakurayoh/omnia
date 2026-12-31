import { type FocusEvent, useEffect, useRef } from 'react';

import { focusContent } from '@/lib/focus';

/**
 * Gives the focus back only when the message that has it goes away. `sonner` also gives it back when it leaves the
 * messages, which stops the Tab key there, so it must never see the focus arrive. Nothing else that listens to the
 * document sees it either, like an open dialog.
 */
export function useMessageFocus() {
    const container = useRef<HTMLDivElement>(null);
    const focused = useRef<Element | null>(null);
    const previous = useRef<HTMLElement | null>(null);

    useEffect(() => {
        if (!container.current) return;
        const observer = new MutationObserver(() => {
            if (!focused.current || focused.current.isConnected) return;
            focused.current = null;
            // A script can move the focus while the window is in the background, where the browser says nothing of it.
            if (document.activeElement !== document.body) return;
            previous.current?.focus({ preventScroll: true });
            if (document.activeElement === document.body) focusContent();
        });
        observer.observe(container.current, { childList: true, subtree: true });

        return () => observer.disconnect();
    }, []);

    return {
        ref: container,
        onFocusCapture(event: FocusEvent<HTMLElement>) {
            event.stopPropagation();
            if (!focused.current) previous.current = event.relatedTarget as HTMLElement | null;
            focused.current = event.target;
        },
        onBlurCapture(event: FocusEvent<HTMLElement>) {
            // When the whole window loses the focus, the message keeps it for the return.
            const staysHere =
                document.activeElement === event.target || event.currentTarget.contains(event.relatedTarget);
            if (!staysHere) focused.current = null;
        },
    };
}
