import { Head } from '@inertiajs/react';

import AppLayout from '@/layouts/app-layout';
import { useTranslation } from '@/lib/i18n';

export default function Collection() {
    const t = useTranslation();

    return (
        <AppLayout>
            <Head title={t('collection.title')} />
            <h1 className="text-2xl font-semibold">{t('collection.title')}</h1>
        </AppLayout>
    );
}
