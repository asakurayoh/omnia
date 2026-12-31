import { Form, Link, usePage } from '@inertiajs/react';
import type { ReactElement } from 'react';

import { PageHeader } from '@/components/page-header';
import { Button } from '@/components/ui/button';
import { type Locale, type Text, useTranslate } from '@/i18n';
import { type CurrentSpace, SpaceLayout } from '@/layouts/space-layout';
import type { ManagerChange } from '@/lib/manager-changes';

export type State = 'ready' | 'waits_for_superadmin' | 'over';

interface Props {
    state: State;
    space: string;
    request: { asker: string; change: ManagerChange; expiresAt: string };
    answer: string;
}

const asks: Record<ManagerChange, Text> = {
    member: ':asker asks that you become a member of the space “:space”. You would no longer be a manager.',
    reader: ':asker asks that you become a reader of the space “:space”. You would no longer be a manager.',
    removal: ':asker asks to remove you from the space “:space”. You would lose access to it.',
};

/** Where the email to a manager leads. Nothing happens until they press a button. */
export default function Agreement({ state, space, request: { asker, change, expiresAt }, answer }: Props) {
    const t = useTranslate();
    const { currentSpace, locale } = usePage<{ currentSpace: CurrentSpace; locale: Locale }>().props;
    const date = new Intl.DateTimeFormat(`${locale}-CA`, { dateStyle: 'long', timeStyle: 'short' });

    return (
        <div className="flex max-w-lg flex-col gap-6">
            <PageHeader title={t('Request about you')} />
            {state === 'over' ? (
                <p>{t('This request no longer waits.')}</p>
            ) : (
                <p className="wrap-anywhere">{t(asks[change], { asker, space })}</p>
            )}
            {state === 'waits_for_superadmin' && (
                <p>{t('It is now up to an administrator of the site. You will get an email if they decide.')}</p>
            )}
            {state === 'ready' ? (
                <>
                    <p className="text-muted-foreground">
                        {t(
                            "If you accept, the change is made at once. If you refuse, or don't answer by :date, an administrator of the site will decide.",
                            { date: date.format(new Date(expiresAt)) },
                        )}
                    </p>
                    <div className="flex flex-wrap gap-2">
                        <Form action={answer} method="post">
                            {({ processing }) => (
                                <Button type="submit" disabled={processing}>
                                    {t('Accept')}
                                </Button>
                            )}
                        </Form>
                        <Form action={answer} method="delete">
                            {({ processing }) => (
                                <Button type="submit" variant="outline" disabled={processing}>
                                    {t('Refuse')}
                                </Button>
                            )}
                        </Form>
                    </div>
                </>
            ) : (
                <div>
                    <Button asChild variant="outline">
                        <Link href={currentSpace.links.home}>{t('Go to the home page')}</Link>
                    </Button>
                </div>
            )}
        </div>
    );
}

Agreement.layout = (page: ReactElement) => <SpaceLayout>{page}</SpaceLayout>;
