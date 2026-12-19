import { Head, usePage } from '@inertiajs/react';

import AppLayout from '@/layouts/app-layout';
import { useTranslation } from '@/lib/i18n';
import type { SharedProps } from '@/types';

export default function Dashboard() {
    const { auth } = usePage<SharedProps>().props;
    const t = useTranslation();

    return (
        <AppLayout>
            <Head title={t('dashboard.title')} />
            <h1 className="text-2xl font-semibold">{t('dashboard.title')}</h1>
            <p className="text-muted-foreground">{t('dashboard.welcome', { name: auth.user?.name ?? '' })}</p>
        </AppLayout>
    );
}
