import { usePage } from '@inertiajs/react';
import { HomeIcon, LayoutGridIcon, LogOutIcon, SettingsIcon, ShieldIcon, UserIcon } from 'lucide-react';
import { type ReactNode, useEffect } from 'react';
import { toast } from 'sonner';

import { useAddresses } from '@/hooks/use-addresses';
import { useTranslate } from '@/i18n';
import { AppLayout } from '@/layouts/app-layout';

/** A page of the main site, for someone who is signed in. */
export function MainLayout({ children }: { children: ReactNode }) {
    const t = useTranslate();
    const { profile, signOut, adminSpaces, adminInstallation } = useAddresses();
    const {
        url,
        flash,
        props: { user },
    } = usePage<{ user: { name: string; superadmin: boolean } }>();
    const path = url?.split('?')[0] ?? '';

    // The flash data is new after each visit, so the same message can show twice in a row.
    useEffect(() => {
        if (typeof flash?.toast === 'string') toast(flash.toast);
    }, [flash]);

    const menu = [{ links: [{ label: t('Home page'), href: '/', icon: HomeIcon, current: path === '/' }] }];
    if (path.startsWith('/admin/')) {
        menu.push({
            links: [
                {
                    label: t('Spaces'),
                    href: adminSpaces,
                    icon: LayoutGridIcon,
                    current: path === adminSpaces || path.startsWith(`${adminSpaces}/`),
                },
                {
                    label: t('Installation settings'),
                    href: adminInstallation,
                    icon: SettingsIcon,
                    current: path === adminInstallation,
                },
            ],
        });
    }

    const account = {
        name: user.name,
        links: [
            { label: t('My profile'), href: profile, icon: UserIcon },
            ...(user.superadmin ? [{ label: t('Administration'), href: adminSpaces, icon: ShieldIcon }] : []),
            { label: t('Sign out'), href: signOut, icon: LogOutIcon, method: 'post' as const },
        ],
    };

    return (
        <AppLayout menu={menu} account={account}>
            {children}
        </AppLayout>
    );
}
