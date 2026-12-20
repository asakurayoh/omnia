import { Form, Head, Link } from '@inertiajs/react';
import { MailCheckIcon, MailXIcon } from 'lucide-react';

import { Button } from '@/components/ui/button';
import { CardContent } from '@/components/ui/card';
import { Spinner } from '@/components/ui/spinner';
import AuthLayout from '@/layouts/auth-layout';
import { useTranslation } from '@/lib/i18n';

type Props = {
    /** The name of the account whose email changes, so that nobody confirms for an account that isn't theirs. */
    account: string | null;
    /** The new address, when the link can still change it. */
    email: string | null;
    /** Why the link can't: tampered with, expired, cancelled, replaced or used (`invalid`), or the address `taken`. */
    problem: 'invalid' | 'taken' | null;
    /** The signed link itself, which the button posts to. */
    action: string;
};

/** Opening the link changes nothing: mail scanners open links too. The button does. */
export default function ConfirmEmail({ account, email, problem, action }: Props) {
    const t = useTranslation();

    if (problem || !email || !account) {
        const title = problem === 'taken' ? t('confirm_email.taken_title') : t('confirm_email.invalid_title');

        return (
            <AuthLayout
                title={title}
                icon={<MailXIcon className="size-8" />}
                description={
                    problem === 'taken' ? t('confirm_email.taken_description') : t('confirm_email.invalid_description')
                }
            >
                <Head title={title} />
                <CardContent className="flex flex-col">
                    <Button render={<Link href="/profile" />}>{t('confirm_email.to_profile')}</Button>
                </CardContent>
            </AuthLayout>
        );
    }

    return (
        <AuthLayout
            title={t('confirm_email.title')}
            icon={<MailCheckIcon className="size-8" />}
            description={
                <>
                    <p>{t.boldMessage('confirm_email.description', { account, email })}</p>
                    <p>{t('confirm_email.sign_in_again')}</p>
                </>
            }
        >
            <Head title={t('confirm_email.title')} />
            <CardContent>
                <Form action={action} method="post" className="flex flex-col">
                    {({ processing }) => (
                        <Button type="submit" disabled={processing}>
                            {processing && <Spinner data-icon="inline-start" />}
                            {t('confirm_email.submit')}
                        </Button>
                    )}
                </Form>
            </CardContent>
        </AuthLayout>
    );
}
