import { Form, Link, usePage } from '@inertiajs/react';
import type { ReactElement } from 'react';

import { PageHeader } from '@/components/page-header';
import { Button } from '@/components/ui/button';
import { useTranslate } from '@/i18n';
import { type CurrentSpace, SpaceLayout } from '@/layouts/space-layout';

interface Props {
    name: string;
    canLeave: boolean;
    action: string;
}

export default function Leave({ name, canLeave, action }: Props) {
    const t = useTranslate();
    const { links } = usePage<{ currentSpace: CurrentSpace }>().props.currentSpace;
    const back = (label: string) => (
        <Button asChild variant="outline">
            <Link href={links.home}>{label}</Link>
        </Button>
    );

    return (
        <div className="flex max-w-lg flex-col gap-6">
            <PageHeader title={t('Leave the space')} />
            {canLeave ? (
                <>
                    <p>
                        {t('You will lose access to “:name” at once. To come back, you will need a new invitation.', {
                            name,
                        })}
                    </p>
                    <Form action={action} method="post">
                        {({ processing }) => (
                            <div className="flex flex-wrap gap-2">
                                <Button type="submit" variant="destructive" disabled={processing}>
                                    {t('Leave the space')}
                                </Button>
                                {back(t('Cancel'))}
                            </div>
                        )}
                    </Form>
                </>
            ) : (
                <>
                    <p>
                        {t(
                            'You are the only manager of “:name”. To leave, first make someone else a manager, in “Members”.',
                            { name },
                        )}
                    </p>
                    <div>{back(t('Go to the home page'))}</div>
                </>
            )}
        </div>
    );
}

Leave.layout = (page: ReactElement) => <SpaceLayout>{page}</SpaceLayout>;
