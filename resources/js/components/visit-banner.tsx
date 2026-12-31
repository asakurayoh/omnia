import { Form, usePage } from '@inertiajs/react';
import { useEffect, useRef } from 'react';

import { Button } from '@/components/ui/button';
import { useTranslate } from '@/i18n';
import type { CurrentSpace } from '@/layouts/space-layout';

/** Tells a superadmin that they visit the space. The other pages have no banner. */
export function VisitBanner() {
    const t = useTranslate();
    const { currentSpace } = usePage<{ currentSpace?: CurrentSpace }>().props;
    const banner = useRef<HTMLElement>(null);
    const leaveVisit = currentSpace?.leaveVisit;

    // Messages and what gets the focus stay under it, whatever the size of the text: see `app.css`.
    useEffect(() => {
        if (!banner.current) return;
        const { style } = document.documentElement;
        const observer = new ResizeObserver(([{ target }]) =>
            style.setProperty('--visit-banner', `${(target as HTMLElement).offsetHeight}px`),
        );
        observer.observe(banner.current);

        return () => {
            observer.disconnect();
            style.removeProperty('--visit-banner');
        };
    }, [leaveVisit]);

    if (!leaveVisit) return null;

    return (
        <section
            ref={banner}
            aria-label={t('Visit')}
            data-visit
            className="flex min-h-14 items-center justify-between gap-3 border-b bg-badge px-4 py-1.5 text-left text-sm font-semibold text-badge-foreground lg:px-8"
        >
            <p className="min-w-0 wrap-anywhere">{t('You are visiting this space as a superadmin')}</p>
            <Form action={leaveVisit} method="delete">
                {({ processing }) => (
                    <Button type="submit" variant="outline" disabled={processing} aria-label={t('Leave the visit')}>
                        {t('Leave')}
                    </Button>
                )}
            </Form>
        </section>
    );
}
