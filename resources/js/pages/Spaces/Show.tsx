import { usePage } from '@inertiajs/react';
import type { ReactElement } from 'react';

import { PageHeader } from '@/components/page-header';
import { useTranslate } from '@/i18n';
import { SpaceLayout } from '@/layouts/space-layout';

export default function Show() {
    const t = useTranslate();
    const { name } = usePage<{ user: { name: string } }>().props.user;

    return (
        <div className="flex flex-col gap-4">
            <PageHeader title={t('Hello :name', { name })} />
            <p className="text-muted-foreground">{t('There is nothing here yet.')}</p>
        </div>
    );
}

Show.layout = (page: ReactElement) => <SpaceLayout>{page}</SpaceLayout>;
