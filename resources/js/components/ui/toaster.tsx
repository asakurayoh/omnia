import { Toaster as Sonner } from 'sonner';

import { useIsComputer } from '@/hooks/use-breakpoint';
import { useMessageFocus } from '@/hooks/use-message-focus';
import { useTranslate } from '@/i18n';

// Under the header, and under the banner of a visit: see `app.css`.
const underHeader = { top: 'var(--under-header)' };

/** Where the messages of `toast()` appear: at the bottom right on a computer, at the top on a phone or a tablet. */
export function Toaster() {
    const t = useTranslate();
    const isComputer = useIsComputer();
    const messageFocus = useMessageFocus();

    return (
        <div {...messageFocus}>
            <Sonner
                theme="light"
                position={isComputer ? 'bottom-right' : 'top-center'}
                offset={isComputer ? undefined : underHeader}
                mobileOffset={underHeader}
                // Behind the header, so that messages slide out from under it.
                style={isComputer ? undefined : { zIndex: 30 }}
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
        </div>
    );
}
