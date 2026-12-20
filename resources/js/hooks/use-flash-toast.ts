import { router, usePage } from '@inertiajs/react';
import { useEffect } from 'react';
import { toast } from '@ui-sdk/react/toast';

import { type Locale, translator } from '@/lib/i18n';

type FlashToast = {
    type: 'success' | 'info' | 'warning' | 'error';
    message: string;
    params?: Record<string, string | number>;
};

/**
 * Show a flashed `toast`. Its message is a translation key, like every message from the server; its `params` show in
 * bold.
 */
export function useFlashToast(): void {
    const { locale } = usePage<{ locale: Locale }>().props;

    useEffect(() => {
        const t = translator(locale);

        return router.on('flash', (event) => {
            const flash = (event as CustomEvent).detail?.flash;
            const data = flash?.toast as FlashToast | undefined;

            if (!data) {
                return;
            }

            toast[data.type](
                data.params ? t.boldMessage(data.message, data.params) : (t.message(data.message) ?? data.message),
            );
        });
    }, [locale]);
}
