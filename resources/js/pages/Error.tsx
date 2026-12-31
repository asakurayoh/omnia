import { Head, Link, usePage } from '@inertiajs/react';

import { type Text, useTranslate } from '@/i18n';
import { PlainLayout } from '@/layouts/plain-layout';

interface Props {
    error: {
        status: number;
    };
}

const messages: Partial<Record<number, Text>> = {
    403: "You don't have access to this page.",
    404: "This page doesn't exist.",
    419: 'This page has expired. Reload it and try again.',
    429: 'Too many requests. Wait a moment and try again.',
    503: 'Omnia is under maintenance. Come back soon.',
};

export default function Error({ error }: Props) {
    const t = useTranslate();
    // An error page can come without the shared props.
    const { siteName } = usePage<{ siteName?: string }>().props;
    const message = t(messages[error.status] ?? 'Something went wrong.');

    return (
        <PlainLayout>
            <Head title={`${message} · ${siteName ?? 'Omnia'}`} />

            <div>
                <p className="text-sm font-semibold text-muted-foreground">{error.status}</p>
                <h1 className="text-2xl font-semibold">{message}</h1>
            </div>
            <Link href="/" className="inline-flex min-h-11 items-center font-semibold underline underline-offset-4">
                {t('Go to the home page')}
            </Link>
        </PlainLayout>
    );
}
