import '../css/app.css';
import { createInertiaApp, router } from '@inertiajs/react';

import { DevToolbarLayout } from '@/components/dev-toolbar';

void createInertiaApp({
    serverHead: true,
    layout: () => DevToolbarLayout,
    progress: {
        color: '#F53003',
    },
});

if (import.meta.env.DEV && typeof document !== 'undefined') {
    document.addEventListener('laravel:restarted', (event) => {
        event.preventDefault();
        router.reload();
    });
}
