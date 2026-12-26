import { router, usePage } from '@inertiajs/react';
import { lazy, type ReactNode, Suspense, useEffect, useState } from 'react';

import type { Revealed } from '@/components/dev-toolbar';
import { Toaster } from '@/components/ui/sonner';
import { useServiceWorker } from '@/hooks/use-service-worker';
import { forgetSelections } from '@/lib/item-selection';
import { applyTheme } from '@/lib/theme';
import type { SharedProps } from '@/types';

/** On its own, so that a production server, which has no toolbar, never sends it nor the menus and dialogs it needs. */
const DevToolbar = lazy(() => import('@/components/dev-toolbar'));

/**
 * The layout around every page: the page, with its toasts, and the dev toolbar over it where the server enables it. It
 * also shows the signed-in user's theme, or the device's once signed out, since Inertia visits, like signing in or out,
 * don't run the root view's script again, and registers the service worker. Signed out, the items selected in this tab
 * are forgotten.
 */
export function DevToolbarLayout({ children }: { children: ReactNode }) {
    const { auth, devToolbar, locale } = usePage<SharedProps>().props;
    const userTheme = auth.user?.theme ?? null;

    const [revealed, setRevealed] = useState<Revealed | null>(null);

    useServiceWorker(locale);
    useEffect(() => applyTheme(userTheme), [userTheme]);

    const signedIn = !!auth.user;
    useEffect(() => {
        if (!signedIn) forgetSelections();
    }, [signedIn]);

    // Here rather than in the toolbar: a full page load flashes before the toolbar has loaded.
    useEffect(
        () =>
            router.on('flash', (event) => {
                const data = (event as CustomEvent).detail?.flash?.devToolbar as Revealed | undefined;

                if (data) {
                    setRevealed(data);
                }
            }),
        [],
    );

    return (
        <>
            {children}
            <Toaster />
            {devToolbar && (
                <Suspense>
                    <DevToolbar devToolbar={devToolbar} revealed={revealed} onClose={() => setRevealed(null)} />
                </Suspense>
            )}
        </>
    );
}
