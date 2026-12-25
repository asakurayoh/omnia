import { useEffect } from 'react';

import type { Locale } from '@/lib/i18n';

/**
 * Registers the service worker, which shows a page of its own when Omnia opens without a connection. The browser checks
 * for a new one at each full page load; a change of language, which has none, checks here. Without HTTPS, browsers have
 * no service worker, and Omnia works without it.
 */
export function useServiceWorker(locale: Locale): void {
    useEffect(() => {
        if (!('serviceWorker' in navigator)) return;

        navigator.serviceWorker
            .register('/sw.js')
            .then((registration) => registration.update())
            .catch(() => {
                // The next page load tries again.
            });
    }, [locale]);
}
