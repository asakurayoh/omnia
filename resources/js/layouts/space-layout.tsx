import { usePage } from '@inertiajs/react';
import { DoorOpenIcon, HomeIcon, UsersIcon } from 'lucide-react';
import type { ReactNode } from 'react';

import { useAccount } from '@/hooks/use-account';
import { useFlashToast } from '@/hooks/use-flash-toast';
import { useTranslate } from '@/i18n';
import { AppLayout } from '@/layouts/app-layout';
import type { Role } from '@/lib/roles';

/** The space of the page. The server only gives the links that the role allows. */
export interface CurrentSpace {
    role: Role;
    links: { home: string; members: string | null; leave: string };
}

/** A page of a space, for its members. */
export function SpaceLayout({ children }: { children: ReactNode }) {
    const t = useTranslate();
    const {
        url,
        props: {
            currentSpace: { links },
        },
    } = usePage<{ currentSpace: CurrentSpace }>();
    const path = url.split('?')[0];
    const account = useAccount([{ label: t('Leave the space'), href: links.leave, icon: DoorOpenIcon }]);
    useFlashToast();

    const menu = [
        {
            links: [
                { label: t('Home page'), href: links.home, icon: HomeIcon, current: path === links.home },
                ...(links.members
                    ? [{ label: t('Members'), href: links.members, icon: UsersIcon, current: path === links.members }]
                    : []),
            ],
        },
    ];

    return (
        <AppLayout menu={menu} account={account}>
            {children}
        </AppLayout>
    );
}
