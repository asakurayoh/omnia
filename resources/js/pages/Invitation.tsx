import { Form, Head, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { Button } from '@/components/ui/button';
import { Field } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { type Text, useTranslate } from '@/i18n';
import { FormLayout } from '@/layouts/form-layout';
import type { Role } from '@/lib/roles';

export type State = 'new' | 'sign_in' | 'ready' | 'other_account' | 'closed' | 'reserved' | 'invalid';

interface Props {
    state: State;
    title: string;
    /** Missing when the link doesn't work. */
    invitation: { id: string; email: string; role: Role; space: string; inviter: string } | null;
    links: { accept: string; session: string };
}

const invites: Record<Role, Text> = {
    manager: ':inviter invites you as a manager.',
    member: ':inviter invites you as a member.',
    reader: ':inviter invites you as a reader.',
};

/** Where the link of an invitation leads. Nothing happens until the person presses a button. */
export default function Invitation({ state, title, invitation, links }: Props) {
    const t = useTranslate();
    const { siteName, user } = usePage<{ siteName: string; user: { name: string } | null }>().props;
    // The address is always the same: the server's title would stay unread.
    const head = <Head title={`${title} · ${siteName}`} />;

    const home = (
        <Link href="/" className="inline-flex min-h-11 items-center underline underline-offset-4">
            {t('Go to the home page')}
        </Link>
    );

    if (!invitation || state === 'invalid') {
        return (
            <FormLayout
                title={title}
                description={t(
                    'It may have expired, or been used, cancelled or replaced. If you received several emails, use the link of the latest one. Otherwise, ask the person who invited you.',
                )}
            >
                {head}
                {home}
            </FormLayout>
        );
    }

    const { id, email, role, inviter } = invitation;
    const accept = (
        <Submit action={links.accept} invitation={id} label={t('Accept the invitation')}>
            {(errors) =>
                state === 'new' && (
                    <Field label={t('Your name')} error={errors.name}>
                        {(control) => <Input {...control} name="name" autoComplete="name" />}
                    </Field>
                )
            }
        </Submit>
    );
    const contents: Record<Exclude<State, 'invalid'>, { explanation?: string; form?: ReactNode }> = {
        new: { explanation: t('You will sign in with :email.', { email }), form: accept },
        ready: { form: accept },
        sign_in: {
            explanation: t(':email already has an account. To accept, sign in with a code sent to this address.', {
                email,
            }),
            form: (
                <Submit action={links.session} invitation={id} label={t('Get a code')}>
                    {(errors) =>
                        errors.email && (
                            <p role="alert" className="text-sm text-destructive">
                                {errors.email}
                            </p>
                        )
                    }
                </Submit>
            ),
        },
        other_account: {
            explanation: t('You are signed in as :name, but this invitation is for :email. Sign out to accept it.', {
                name: user?.name ?? '',
                email,
            }),
            form: <Submit action={links.session} method="delete" invitation={id} label={t('Sign out')} />,
        },
        closed: {
            explanation: t(
                'This space is closed for now. If it reopens before the invitation expires, this link will work again.',
            ),
        },
        reserved: {
            explanation: t(
                'An account just stopped using :email, and can still take it back. Try again in a few days.',
                { email },
            ),
        },
    };
    const { explanation, form } = contents[state];

    return (
        <FormLayout title={title} description={t(invites[role], { inviter })}>
            {head}
            {explanation && <p className="wrap-anywhere">{explanation}</p>}
            {form}
            {['other_account', 'closed', 'reserved'].includes(state) && home}
        </FormLayout>
    );
}

interface SubmitProps {
    action: string;
    method?: 'post' | 'delete';
    invitation: string;
    label: string;
    children?: (errors: Partial<Record<string, string>>) => ReactNode;
}

function Submit({ action, method = 'post', invitation, label, children }: SubmitProps) {
    return (
        <Form action={action} method={method}>
            {({ errors, processing }) => (
                <div className="flex flex-col gap-4">
                    {/* Another tab may have opened another invitation since. */}
                    <input type="hidden" name="invitation" value={invitation} />
                    {children?.(errors)}
                    <Button type="submit" disabled={processing}>
                        {label}
                    </Button>
                </div>
            )}
        </Form>
    );
}
