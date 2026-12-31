import { Head, Link } from '@inertiajs/react';

import { type Text, useTranslate } from '@/i18n';
import { FormLayout } from '@/layouts/form-layout';
import type { Kind } from '@/pages/Profile/EmailLink';

interface Props {
    kind: Kind;
    done: boolean;
}

interface Result {
    title: Text;
    description: Text;
}

const results: Record<Kind, Result> = {
    confirm: { title: 'Your address was changed', description: 'Use the new one the next time you sign in.' },
    undo: { title: 'Your old address is back', description: 'You are signed out everywhere.' },
};

const failure: Result = {
    title: "This link doesn't work",
    description: 'It may have expired, or been used or replaced already.',
};

export default function EmailLinkResult({ kind, done }: Props) {
    const t = useTranslate();
    const { title, description } = done ? results[kind] : failure;

    return (
        <FormLayout title={t(title)} description={t(description)}>
            {/* The address is still the one of the form: the server's title would stay unread. */}
            <Head title={`${t(title)} · Omnia`} />

            <Link href="/" className="inline-flex min-h-11 items-center underline underline-offset-4">
                {t('Go to the home page')}
            </Link>
        </FormLayout>
    );
}
