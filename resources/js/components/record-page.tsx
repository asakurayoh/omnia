import { Link } from '@inertiajs/react';
import { ChevronLeftIcon } from 'lucide-react';
import type { ReactNode } from 'react';

import { useTranslation } from '@/lib/i18n';
import { showDay } from '@/lib/dates';

/** The way back to a list from the page of one of its records, like “‹ Books”. */
export function BackLink({ href, label }: { href: string; label: string }) {
    return (
        <Link
            href={href}
            className="text-muted-foreground hover:text-foreground focus-visible:ring-ring/50 -ml-1 flex max-w-full items-center gap-1.5 self-start rounded-sm text-sm outline-none focus-visible:ring-[3px]"
        >
            <ChevronLeftIcon aria-hidden className="size-4 shrink-0" />
            <span className="min-w-0 break-words">{label}</span>
        </Link>
    );
}

/** The days a record was added and last edited, the second only when it's another one, in the browser's time zone. */
function RecordDates({ record }: { record: { created_at: string; updated_at: string } }) {
    const t = useTranslation();
    const added = showDay(record.created_at, t.locale);
    const edited = showDay(record.updated_at, t.locale);

    return (
        <div className="text-muted-foreground ml-auto text-right text-xs">
            <p>{t('record.added_on', { date: added })}</p>
            {edited !== added && <p>{t('record.edited_on', { date: edited })}</p>}
        </div>
    );
}

/**
 * The page of a record: its image at the left, then its heading, its properties, and its actions beside its dates. On a
 * phone, everything stacks. Without an `image`, the rest takes the full width. `children` are the properties, which
 * draw the line above them.
 */
export function RecordPage({
    back,
    image,
    heading,
    actions,
    record,
    children,
}: {
    back: { href: string; label: string };
    image?: ReactNode;
    heading: ReactNode;
    actions: ReactNode;
    record: { created_at: string; updated_at: string };
    children: ReactNode;
}) {
    return (
        <>
            <BackLink {...back} />
            <article className="flex flex-col gap-6 md:flex-row md:items-start md:gap-8">
                {image}
                <div className="@container flex min-w-0 flex-1 flex-col gap-6">
                    {heading}
                    {children}
                    <footer className="flex flex-wrap items-center gap-x-4 gap-y-2 border-t pt-4">
                        <div className="flex items-center gap-1">{actions}</div>
                        <RecordDates record={record} />
                    </footer>
                </div>
            </article>
        </>
    );
}
