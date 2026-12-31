import { Link } from '@inertiajs/react';

import { useTranslate } from '@/i18n';
import { PlainLayout } from '@/layouts/plain-layout';

export default function Closed() {
    const t = useTranslate();

    return (
        <PlainLayout>
            <div className="flex flex-col gap-1.5">
                <h1 className="text-2xl font-semibold">{t('This space is closed.')}</h1>
                <p className="text-muted-foreground">{t('Its data is kept.')}</p>
            </div>
            <Link href="/" className="inline-flex min-h-11 items-center font-semibold underline underline-offset-4">
                {t('Go to the home page')}
            </Link>
        </PlainLayout>
    );
}
