import { Link, usePage } from '@inertiajs/react';
import { ShieldIcon } from 'lucide-react';
import type { ReactElement } from 'react';

import { PageHeader } from '@/components/page-header';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { useAddresses } from '@/hooks/use-addresses';
import { useTranslate } from '@/i18n';
import { MainLayout } from '@/layouts/main-layout';

interface Space {
    name: string;
    path: string;
    state: 'open' | 'closed';
}

export default function Home({ spaces }: { spaces: Space[] }) {
    const t = useTranslate();
    const { adminSpaces } = useAddresses();
    const { superadmin } = usePage<{ user: { superadmin: boolean } }>().props.user;

    const title = () => {
        if (spaces.length === 0) return t("You don't belong to any space");

        return spaces.some(({ state }) => state === 'open') ? t('Choose a space') : t('No space is open for now');
    };

    return (
        <div className="flex max-w-lg flex-col gap-6">
            <PageHeader title={title()} />
            {spaces.length > 0 ? (
                <ul className="flex flex-col gap-3">
                    {spaces.map((space) => (
                        <li key={space.path}>
                            <SpaceCard space={space} />
                        </li>
                    ))}
                </ul>
            ) : (
                <p className="text-muted-foreground">{t('To open one, ask its manager to invite you.')}</p>
            )}
            {superadmin && (
                <Button asChild variant="outline" className="self-start">
                    <Link href={adminSpaces}>
                        <ShieldIcon aria-hidden="true" />
                        {t('Go to the administration')}
                    </Link>
                </Button>
            )}
        </div>
    );
}

Home.layout = (page: ReactElement) => <MainLayout>{page}</MainLayout>;

/** A closed space doesn't open, so it isn't a link. */
function SpaceCard({ space: { name, path, state } }: { space: Space }) {
    const t = useTranslate();
    const content = (
        <>
            <span className="min-w-0 wrap-anywhere">
                <span className="block font-semibold">{name}</span>
                <span className="block text-sm text-muted-foreground">{path}</span>
            </span>
            {state === 'closed' && <Badge>{t('Closed')}</Badge>}
        </>
    );
    const card = 'flex min-h-11 items-center justify-between gap-4 rounded-md border px-4 py-3';

    return state === 'closed' ? (
        <div className={card}>{content}</div>
    ) : (
        <Link href={path} className={`${card} bg-card hover:border-foreground`}>
            {content}
        </Link>
    );
}
