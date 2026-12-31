import { Form, usePage } from '@inertiajs/react';
import { UserPlusIcon } from 'lucide-react';
import { type ReactElement, type ReactNode, useState } from 'react';

import { DialogButtons } from '@/components/dialog-buttons';
import { AskManager, type ManagerRequest, ManagerRequests } from '@/components/manager-requests';
import { PageHeader } from '@/components/page-header';
import { RoleChoice } from '@/components/role-choice';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogTrigger } from '@/components/ui/dialog';
import { Field } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Table } from '@/components/ui/table';
import { type Locale, useTranslate } from '@/i18n';
import { SpaceLayout } from '@/layouts/space-layout';
import { focusContent } from '@/lib/focus';
import { type Role, roleNames } from '@/lib/roles';

interface Member {
    id: number;
    name: string;
    email: string;
    role: Role;
    isYou: boolean;
    link: string;
    /** Where to ask another manager to agree to a change, unless a request already waits. */
    ask: string | null;
}

interface Invitation {
    id: string;
    email: string;
    role: Role;
    expiresAt: string;
    expired: boolean;
    link: string;
}

interface Props {
    members: Member[];
    requests: ManagerRequest[];
    invitations: Invitation[];
    links: { invite: string };
}

export default function Members({ members, requests, invitations, links }: Props) {
    const t = useTranslate();
    const { locale } = usePage<{ locale: Locale }>().props;
    const date = new Intl.DateTimeFormat(`${locale}-CA`, { dateStyle: 'medium' });

    const actions = (member: Member) => {
        if (member.role !== 'manager') return <MemberActions member={member} />;
        if (!member.ask) return '—';

        return (
            <Actions>
                <AskManager name={member.name} action={member.ask} />
            </Actions>
        );
    };

    return (
        <div className="flex flex-col gap-8">
            <PageHeader title={t('Members')} count={members.length} action={<Invite action={links.invite} />} />
            <Table
                label={t('Members')}
                columns={[t('Name'), t('Email'), t('Role'), t('Actions')]}
                rows={members.map((member) => ({
                    key: member.id,
                    cells: [
                        <span className="font-semibold">
                            {member.isYou ? t(':name (you)', { name: member.name }) : member.name}
                        </span>,
                        member.email,
                        t(roleNames[member.role]),
                        actions(member),
                    ],
                }))}
            />

            {requests.length > 0 && <ManagerRequests requests={requests} />}

            {invitations.length > 0 && (
                <section aria-labelledby="invitations" className="flex flex-col gap-4">
                    <h2 id="invitations" className="text-lg font-semibold">
                        {t('Invitations that wait')}
                    </h2>
                    <Table
                        label={t('Invitations that wait')}
                        columns={[t('Email'), t('Role'), t('Expires on'), t('Actions')]}
                        rows={invitations.map((invitation) => ({
                            key: invitation.id,
                            cells: [
                                <span className="font-semibold">{invitation.email}</span>,
                                t(roleNames[invitation.role]),
                                invitation.expired ? (
                                    <Badge>{t('Expired')}</Badge>
                                ) : (
                                    date.format(new Date(invitation.expiresAt))
                                ),
                                <InvitationActions invitation={invitation} />,
                            ],
                        }))}
                    />
                </section>
            )}
        </div>
    );
}

Members.layout = (page: ReactElement) => <SpaceLayout>{page}</SpaceLayout>;

function Actions({ children }: { children: ReactNode }) {
    // Only with large text: at the normal size, a long label would wrap on a narrow phone.
    return <div className="flex flex-wrap gap-2 max-lg:justify-end @max-3xs:*:max-w-full">{children}</div>;
}

function Invite({ action }: { action: string }) {
    const t = useTranslate();
    const [open, setOpen] = useState(false);

    return (
        <Dialog open={open} onOpenChange={setOpen}>
            <DialogTrigger asChild>
                <Button>
                    <UserPlusIcon aria-hidden="true" />
                    {t('Invite someone')}
                </Button>
            </DialogTrigger>
            <DialogContent
                title={t('Invite someone')}
                description={t('They get an email with a link, which works for 7 days.')}
            >
                <Form action={action} method="post" onSuccess={() => setOpen(false)}>
                    {({ errors, processing }) => (
                        <div className="flex flex-col gap-5">
                            <Field label={t('Email')} error={errors.email}>
                                {(control) => <Input {...control} type="email" name="email" autoComplete="off" />}
                            </Field>
                            <RoleChoice selected="member" error={errors.role} />
                            <DialogButtons>
                                <Button type="submit" disabled={processing}>
                                    {t('Send the invitation')}
                                </Button>
                            </DialogButtons>
                        </div>
                    )}
                </Form>
            </DialogContent>
        </Dialog>
    );
}

function MemberActions({ member: { name, role, link } }: { member: Member }) {
    const t = useTranslate();
    const [changing, setChanging] = useState(false);
    const [removing, setRemoving] = useState(false);

    return (
        <Actions>
            <Dialog open={changing} onOpenChange={setChanging}>
                <DialogTrigger asChild>
                    <Button variant="outline" aria-label={t('Change the role of :name', { name })}>
                        {t('Change the role')}
                    </Button>
                </DialogTrigger>
                <DialogContent title={t('Role of :name', { name })}>
                    <Form action={link} method="put" onSuccess={() => setChanging(false)}>
                        {({ errors, processing }) => (
                            <div className="flex flex-col gap-5">
                                <RoleChoice selected={role} error={errors.role} />
                                <DialogButtons>
                                    <Button type="submit" disabled={processing}>
                                        {t('Save')}
                                    </Button>
                                </DialogButtons>
                            </div>
                        )}
                    </Form>
                </DialogContent>
            </Dialog>

            <Dialog open={removing} onOpenChange={setRemoving}>
                <DialogTrigger asChild>
                    <Button variant="outline" aria-label={t('Remove :name', { name })}>
                        {t('Remove')}
                    </Button>
                </DialogTrigger>
                <DialogContent
                    title={t('Remove :name?', { name })}
                    description={t(
                        'They lose access to the space at once. To come back, they will need an invitation.',
                    )}
                >
                    <Form
                        action={link}
                        method="delete"
                        onSuccess={() => {
                            setRemoving(false);
                            focusContent();
                        }}
                    >
                        {({ processing }) => (
                            <DialogButtons>
                                <Button type="submit" variant="destructive" disabled={processing}>
                                    {t('Remove')}
                                </Button>
                            </DialogButtons>
                        )}
                    </Form>
                </DialogContent>
            </Dialog>
        </Actions>
    );
}

function InvitationActions({ invitation: { email, link } }: { invitation: Invitation }) {
    const t = useTranslate();

    return (
        <Actions>
            <Form action={link} method="put" options={{ preserveScroll: true }} onSuccess={focusContent}>
                {({ processing }) => (
                    <Button
                        type="submit"
                        variant="outline"
                        disabled={processing}
                        aria-label={t('Send again to :email', { email })}
                    >
                        {t('Send again')}
                    </Button>
                )}
            </Form>
            <Form action={link} method="delete" options={{ preserveScroll: true }} onSuccess={focusContent}>
                {({ processing }) => (
                    <Button
                        type="submit"
                        variant="outline"
                        disabled={processing}
                        aria-label={t('Cancel the invitation of :email', { email })}
                    >
                        {t('Cancel')}
                    </Button>
                )}
            </Form>
        </Actions>
    );
}
