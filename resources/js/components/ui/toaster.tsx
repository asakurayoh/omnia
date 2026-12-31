import { Toaster as Sonner } from 'sonner';

import { useTranslate } from '@/i18n';

/** Where the messages of `toast()` appear. */
export function Toaster() {
    const t = useTranslate();

    return (
        <Sonner
            theme="light"
            containerAriaLabel={t('Messages')}
            toastOptions={{
                style: {
                    background: 'var(--card)',
                    borderColor: 'var(--border)',
                    color: 'var(--foreground)',
                    fontFamily: 'inherit',
                },
            }}
        />
    );
}
