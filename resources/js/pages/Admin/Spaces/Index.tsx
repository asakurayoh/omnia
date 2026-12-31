import { Link } from '@inertiajs/react';
import { PlusIcon } from 'lucide-react';
import type { ReactElement } from 'react';

import { EnterSpace } from '@/components/enter-space';
import { PageHeader } from '@/components/page-header';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Actions, Table } from '@/components/ui/table';
import { useAddresses } from '@/hooks/use-addresses';
import { type Locale, useTranslate } from '@/i18n';
import { MainLayout } from '@/layouts/main-layout';

interface Props {
    spaces: {
        id: string;
        name: string;
        address: string;
        language: Locale;
        state: 'open' | 'closed';
        /** The day its data will be erased, when it is being deleted. */
        eraseOn: string | null;
        managers: string[];
        members: number;
        /** The one of the first manager, until there is one. */
        invitation: { email: string; expired: boolean } | null;
        /** Those about its managers that wait for a superadmin. */
        requests: unknown[];
        links: { edit: string; visit: string };
    }[];
}

export default function Index({ spaces }: Props) {
    const t = useTranslate();
    const { adminNewSpace } = useAddresses();
    const languages = { fr: t('French'), en: t('English') };
    const states = { open: t('Open'), closed: t('Closed') };

    const invited = (invitation: Props['spaces'][number]['invitation']) => {
        if (!invitation) return t('Nobody invited');

        return invitation.expired
            ? t('The invitation of :email expired', { email: invitation.email })
            : t(':email was invited', { email: invitation.email });
    };

    const create = (
        <Button asChild>
            <Link href={adminNewSpace}>
                <PlusIcon aria-hidden="true" />
                {t('Create a space')}
            </Link>
        </Button>
    );

    if (spaces.length === 0) {
        return (
            <div className="flex flex-col items-start gap-4">
                <PageHeader title={t('Spaces')} />
                <p className="max-w-prose text-muted-foreground">
                    {t(
                        'A space belongs to a family, a friend or a club. It has its own address and its own members, and nobody else sees what it contains.',
                    )}
                </p>
                {create}
            </div>
        );
    }

    return (
        <div className="flex flex-col gap-6">
            <PageHeader title={t('Spaces')} count={spaces.length} action={create} />
            <Table
                label={t('Spaces')}
                columns={[
                    t('Name'),
                    t('Address'),
                    t('Language'),
                    t('Managers'),
                    t('Members'),
                    t('Status'),
                    t('Actions'),
                ]}
                rows={spaces.map(
                    ({
                        id,
                        name,
                        address,
                        language,
                        managers,
                        members,
                        invitation,
                        state,
                        requests,
                        eraseOn,
                        links,
                    }) => ({
                        key: id,
                        cells: [
                            <Link
                                href={links.edit}
                                className="inline-flex min-h-11 items-center font-semibold underline underline-offset-4 max-lg:text-right lg:min-h-0 lg:min-w-18"
                            >
                                {name}
                            </Link>,
                            `/${address}`,
                            <span className="whitespace-nowrap">{languages[language]}</span>,
                            managers.length > 0 ? managers.join(', ') : invited(invitation),
                            members,
                            eraseOn ? (
                                <div className="flex flex-col items-end gap-1 lg:items-start">
                                    <Badge>{t('Being deleted')}</Badge>
                                    <span className="text-right text-muted-foreground lg:text-left">
                                        {t('Its data will be erased on :date', { date: eraseOn })}
                                    </span>
                                </div>
                            ) : (
                                <div className="flex flex-col items-end gap-1 lg:items-start">
                                    <Badge className="whitespace-nowrap">{states[state]}</Badge>
                                    {requests.length > 0 && (
                                        <span className="text-right font-semibold lg:text-left">
                                            {t('Requests to decide: :count', { count: requests.length })}
                                        </span>
                                    )}
                                </div>
                            ),
                            eraseOn ? (
                                '—'
                            ) : (
                                <Actions>
                                    <EnterSpace name={name} visit={links.visit} />
                                </Actions>
                            ),
                        ],
                    }),
                )}
            />
        </div>
    );
}

Index.layout = (page: ReactElement) => <MainLayout>{page}</MainLayout>;
