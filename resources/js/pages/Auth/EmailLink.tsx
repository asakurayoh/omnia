import { Head, Link } from '@inertiajs/react';
import { MailCheckIcon, MailXIcon, ShieldAlertIcon } from 'lucide-react';

import { Form } from '@/components/form';
import { Button } from '@/components/ui/button';
import { CardContent } from '@/components/ui/card';
import { Spinner } from '@/components/ui/spinner';
import AuthLayout from '@/layouts/auth-layout';
import { useTranslation } from '@/lib/i18n';

type Props = {
    /** `confirm`: the link sent to a new address. `revert`: the "It wasn't me" link sent to the old one. */
    purpose: 'confirm' | 'revert';
    /** The name of the account whose email changes, so that nobody uses the link for an account that isn't theirs. */
    account: string | null;
    /** The address the link sets, when it still can. */
    email: string | null;
    /** Why it can't: tampered with, expired, cancelled, replaced or used (`invalid`), or the address `taken`. */
    problem: 'invalid' | 'taken' | null;
    /** The signed link itself, which the button posts to. */
    action: string;
};

/** Opening the link changes nothing: mail scanners open links too. The button does. */
export default function EmailLink({ purpose, account, email, problem, action }: Props) {
    const t = useTranslation();

    if (problem || !email || !account) {
        const title = problem === 'taken' ? t('email_link.taken_title') : t('email_link.invalid_title');

        return (
            <AuthLayout
                title={title}
                icon={<MailXIcon className="size-8" />}
                description={
                    problem === 'taken' ? t('email_link.taken_description') : t('email_link.invalid_description')
                }
            >
                <Head title={title} />
                <CardContent className="flex flex-col">
                    <Button render={<Link href="/" />}>{t('email_link.to_app')}</Button>
                </CardContent>
            </AuthLayout>
        );
    }

    const confirming = purpose === 'confirm';
    const title = confirming ? t('email_link.confirm_title') : t('email_link.revert_title');

    return (
        <AuthLayout
            title={title}
            icon={confirming ? <MailCheckIcon className="size-8" /> : <ShieldAlertIcon className="size-8" />}
            description={
                <>
                    <p>
                        {t.boldMessage(
                            confirming ? 'email_link.confirm_description' : 'email_link.revert_description',
                            { account, email },
                        )}
                    </p>
                    <p>{t('email_link.signed_out')}</p>
                </>
            }
        >
            <Head title={title} />
            <CardContent>
                <Form action={action} method="post" className="flex flex-col">
                    {({ processing }) => (
                        <Button type="submit" disabled={processing}>
                            {processing && <Spinner data-icon="inline-start" />}
                            {confirming ? t('email_link.confirm_submit') : t('email_link.revert_submit')}
                        </Button>
                    )}
                </Form>
            </CardContent>
        </AuthLayout>
    );
}
