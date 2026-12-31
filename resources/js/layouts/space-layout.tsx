import { usePage } from '@inertiajs/react';
import { DoorOpenIcon, HistoryIcon, HomeIcon, SettingsIcon, ShapesIcon, UsersIcon } from 'lucide-react';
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
        itemTypes: string | null;
        sharedFields: string | null;
        members: string | null;
        settings: string | null;
        journal: string | null;
        /** Missing for a visitor, who isn't a member. */
        leave: string | null;
    };
    /** Where a superadmin ends their visit, or `null` for a member. */
    leaveVisit: string | null;
}

/** A page of a space, for its members and the superadmins who visit it. */
export function SpaceLayout({ children }: { children: ReactNode }) {
    const t = useTranslate();
    const {
        url,
        props: {
            currentSpace: { links },
        },
    } = usePage<{ currentSpace: CurrentSpace }>();
    const path = url.split('?')[0];
    const account = useAccount(
        links.leave ? [{ label: t('Leave the space'), href: links.leave, icon: DoorOpenIcon }] : [],
    );
    useFlashToast();

    // The form of an item type belongs to its list, but every page starts with the address of the home page.
    const isCurrent = (href: string) => path === href || (href !== links.home && path.startsWith(`${href}/`));
    const sharedFields = links.sharedFields
        ? [{ label: t('Shared fields'), href: links.sharedFields, current: isCurrent(links.sharedFields) }]
        : undefined;
    const pages = [
        { label: t('Home page'), href: links.home, icon: HomeIcon },
        { label: t('Item types'), href: links.itemTypes, icon: ShapesIcon, children: sharedFields },
        { label: t('Members'), href: links.members, icon: UsersIcon },
        { label: t('Settings'), href: links.settings, icon: SettingsIcon },
        { label: t('Journal'), href: links.journal, icon: HistoryIcon },
    ];
    const menu = [
        {
            links: pages.flatMap(({ href, ...page }) => (href ? [{ ...page, href, current: isCurrent(href) }] : [])),
        },
    ];

    return (
        <AppLayout menu={menu} account={account}>
            {children}
        </AppLayout>
    );
}
