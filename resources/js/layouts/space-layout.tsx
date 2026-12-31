import { usePage } from '@inertiajs/react';
import { DoorOpenIcon, HistoryIcon, HomeIcon, SettingsIcon, UsersIcon } from 'lucide-react';
import type { ReactNode } from 'react';

import { useAccount } from '@/hooks/use-account';
import { useFlashToast } from '@/hooks/use-flash-toast';
import { useTranslate } from '@/i18n';
import { AppLayout } from '@/layouts/app-layout';
import type { Role } from '@/lib/roles';

/** The space of the page. The server only gives the links that the role allows. */
export interface CurrentSpace {
    role: Role;
    links: {
        home: string;
        members: string | null;
        settings: string | null;
        journal: string | null;
        leave: string;
    };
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

    const pages = [
        { label: t('Home page'), href: links.home, icon: HomeIcon },
        { label: t('Members'), href: links.members, icon: UsersIcon },
        { label: t('Settings'), href: links.settings, icon: SettingsIcon },
        { label: t('Journal'), href: links.journal, icon: HistoryIcon },
    ];
    const menu = [
        {
            links: pages.flatMap(({ href, ...page }) => (href ? [{ ...page, href, current: path === href }] : [])),
        },
    ];

    return (
        <AppLayout menu={menu} account={account}>
            {children}
        </AppLayout>
    );
}
