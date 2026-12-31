import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import { announcePageChanges } from '@/lib/page-changes';

void createInertiaApp({
    serverHead: true,
    progress: {
        color: 'var(--brand)',
    },
});

if (typeof document !== 'undefined') {
    router.on('navigate', ({ detail: { page } }) => {
        if (typeof page.props.locale === 'string') {
            document.documentElement.lang = page.props.locale;
        }
    });

    announcePageChanges();
}

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
