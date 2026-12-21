import { Link } from '@inertiajs/react';
import { ChevronLeftIcon, ChevronRightIcon } from 'lucide-react';
import type { ReactNode } from 'react';

import { Button } from '@/components/ui/button';
import { useTranslation } from '@/lib/i18n';
import type { Paginator } from '@/types';

/** Previous and next links around the page number; hidden when everything fits on one page. */
export function Pagination({
    paginator,
    preserveScroll = true,
}: {
    paginator: Paginator<unknown>;
    /** Whether changing page keeps the scroll position, or shows the top of the new page. */
    preserveScroll?: boolean;
}) {
    const t = useTranslation();

    if (paginator.last_page <= 1) {
        return null;
    }

    return (
        <nav className="flex items-center justify-between gap-4">
            <PageLink href={paginator.prev_page_url} preserveScroll={preserveScroll}>
                <ChevronLeftIcon data-icon="inline-start" />
                {t('common.previous')}
            </PageLink>
            <span className="text-muted-foreground text-sm">
                {t('common.page', { page: paginator.current_page, total: paginator.last_page })}
            </span>
            <PageLink href={paginator.next_page_url} preserveScroll={preserveScroll}>
                {t('common.next')}
                <ChevronRightIcon data-icon="inline-end" />
            </PageLink>
        </nav>
    );
}

function PageLink({
    href,
    preserveScroll,
    children,
}: {
    href: string | null;
    preserveScroll: boolean;
    children: ReactNode;
}) {
    if (!href) {
        return (
            <Button variant="outline" size="sm" disabled>
                {children}
            </Button>
        );
    }

    return (
        <Button variant="outline" size="sm" render={<Link href={href} preserveScroll={preserveScroll} />}>
            {children}
        </Button>
    );
}
