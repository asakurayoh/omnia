import { Toaster as Sonner } from 'sonner';

import { useIsComputer } from '@/hooks/use-breakpoint';
import { useTranslate } from '@/i18n';

// Under the header, which is 56 px high.
const underHeader = { top: 64 };

/** Where the messages of `toast()` appear: at the bottom right on a computer, at the top on a phone or a tablet. */
export function Toaster() {
    const t = useTranslate();
    const isComputer = useIsComputer();

    return (
        <Sonner
            theme="light"
            position={isComputer ? 'bottom-right' : 'top-center'}
            offset={isComputer ? undefined : underHeader}
            mobileOffset={underHeader}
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
