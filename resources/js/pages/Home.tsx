import { usePage } from '@inertiajs/react';
import type { ReactElement } from 'react';

import { PageHeader } from '@/components/page-header';
import { useTranslate } from '@/i18n';
import { MainLayout } from '@/layouts/main-layout';

export default function Home() {
    const t = useTranslate();
    const { user } = usePage<{ user: { name: string } }>().props;

    return (
        <div className="flex flex-col gap-4">
            <PageHeader title={t('Hello :name', { name: user.name })} />
            <p className="text-muted-foreground">{t('There is nothing here yet.')}</p>
        </div>
    );
}

Home.layout = (page: ReactElement) => <MainLayout>{page}</MainLayout>;
