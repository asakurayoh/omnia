import { usePage } from '@inertiajs/react';
import type { ReactElement } from 'react';

import { PageHeader } from '@/components/page-header';
import { Pager, type Pages } from '@/components/pager';
import { Badge } from '@/components/ui/badge';
import { Table } from '@/components/ui/table';
import { type Locale, useTranslate } from '@/i18n';
import { SpaceLayout } from '@/layouts/space-layout';

interface Entry {
    id: string;
    /** The person's name at that time. */
    who: string | null;
    what: string;
    details: { label: string; value: string }[];
    /** Whether a superadmin did it while visiting the space. */
    duringVisit: boolean;
    at: string;
}

export default function Journal({ entries, pages }: { entries: Entry[]; pages: Pages }) {
    const t = useTranslate();
    const { locale } = usePage<{ locale: Locale }>().props;
    const date = new Intl.DateTimeFormat(`${locale}-CA`, { dateStyle: 'medium', timeStyle: 'short' });

    return (
        <div className="flex flex-col gap-6">
            <PageHeader title={t('Journal')} />
            {entries.length > 0 ? (
                <Table
                    label={t('Journal')}
                    columns={[t('What'), t('Who'), t('When')]}
                    rows={entries.map(({ id, who, what, details, duringVisit, at }) => ({
                        key: id,
                        cells: [
                            <div className="max-lg:text-right">
                                <p className="font-semibold">{what}</p>
                                {details.map(({ label, value }) => (
                                    <p key={label} className="text-muted-foreground">
                                        {t(':label: :value', { label, value })}
                                    </p>
                                ))}
                            </div>,
                            <div className="flex flex-col items-end gap-1 lg:items-start">
                                <span className="max-lg:text-right">{who ?? '—'}</span>
                                {duringVisit && <Badge>{t('During a visit')}</Badge>}
                            </div>,
                            <time dateTime={at}>{date.format(new Date(at))}</time>,
                        ],
                    }))}
                />
            ) : (
                <p className="text-muted-foreground">{t('Nothing has happened yet.')}</p>
            )}
            <Pager pages={pages} />
        </div>
    );
}

Journal.layout = (page: ReactElement) => <SpaceLayout>{page}</SpaceLayout>;
