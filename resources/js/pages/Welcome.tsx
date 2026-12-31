import { useTranslate } from '@/i18n';
import { PlainLayout } from '@/layouts/plain-layout';

export default function Welcome() {
    const t = useTranslate();

    return (
        <PlainLayout>
            <h1 className="text-2xl font-semibold">{t('Manage your collection of everything')}</h1>
        </PlainLayout>
    );
}
