import { Head, Link, usePage } from '@inertiajs/react';

import { type Text, useTranslate } from '@/i18n';
import { FormLayout } from '@/layouts/form-layout';

interface Props {
    /** Missing when the link did nothing. */
    result: 'changed' | 'restored' | null;
}

interface Message {
    title: Text;
    description: Text;
}

const messages: Record<NonNullable<Props['result']>, Message> = {
    changed: { title: 'Your address was changed', description: 'Use the new one the next time you sign in.' },
    restored: { title: 'Your old address is back', description: 'You are signed out everywhere.' },
};

const failure: Message = {
    title: "This link doesn't work",
    description:
        'It may have expired, or been used already. If you received several emails, use the link of the latest one.',
};

export default function EmailLinkResult({ result }: Props) {
    const t = useTranslate();
    const { siteName } = usePage<{ siteName: string }>().props;
    const { title, description } = result ? messages[result] : failure;

    return (
        <FormLayout title={t(title)} description={t(description)}>
            {/* The address is still the one of the form: the server's title would stay unread. */}
            <Head title={`${t(title)} · ${siteName}`} />

            <Link href="/" className="inline-flex min-h-11 items-center underline underline-offset-4">
                {t('Go to the home page')}
            </Link>
        </FormLayout>
    );
}
