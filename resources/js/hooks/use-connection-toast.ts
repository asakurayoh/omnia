import { router } from '@inertiajs/react';
import { useEffect } from 'react';

import { isConnectionLost, toastConnectionLost } from '@/lib/connection';
import { useTranslation } from '@/lib/i18n';

/** Says it when a link or a form can't reach the server: the page stays as it is, with what was typed in it. */
export function useConnectionToast(): void {
    const t = useTranslation();

    useEffect(
        () =>
            router.on('networkError', (event) => {
                if (!isConnectionLost(event.detail.error)) return;

                event.preventDefault();
                toastConnectionLost(t);
            }),
        [t],
    );
}
