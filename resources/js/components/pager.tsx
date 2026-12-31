import { Link } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { useTranslate } from '@/i18n';
import { focusContent } from '@/lib/focus';

export interface Pages {
    path: string;
    current: number;
    last: number;
}

/** The links between the pages of a list whose newest entries come first. */
export function Pager({ pages: { path, current, last } }: { pages: Pages }) {
    const t = useTranslate();
    if (last === 1) return null;

    // The link that was pressed can be gone from the next page, so the focus goes back to the top.
    const link = (page: number, label: string) => (
        <Button asChild variant="outline">
            <Link href={`${path}?page=${page}`} preserveState onSuccess={focusContent}>
                {label}
            </Link>
        </Button>
    );

    return (
        <nav aria-label={t('Pages')} className="flex flex-wrap items-center justify-between gap-3">
            <div className="flex-1">{current > 1 && link(current - 1, t('Newer'))}</div>
            <p role="status" className="text-sm text-muted-foreground">
                {t('Page :current of :last', { current, last })}
            </p>
            <div className="flex flex-1 justify-end">{current < last && link(current + 1, t('Older'))}</div>
        </nav>
    );
}
