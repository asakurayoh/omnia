import { usePage } from '@inertiajs/react';
import { HomeIcon, LayoutGridIcon, LogOutIcon, SettingsIcon, ShieldIcon } from 'lucide-react';
import { type ReactNode, useEffect } from 'react';
import { toast } from 'sonner';

import { useAddresses } from '@/hooks/use-addresses';
import { useTranslate } from '@/i18n';
import { AppLayout } from '@/layouts/app-layout';

interface Shared {
    user: { name: string; superadmin: boolean };
    /** What the last action did, once. */
    status: string | null;
}

/** A page of the main site, for someone who is signed in. */
export function MainLayout({ children }: { children: ReactNode }) {
    const t = useTranslate();
    const { signOut, adminSpaces, adminInstallation } = useAddresses();
    const { url, props } = usePage<{ [Key in keyof Shared]: Shared[Key] }>();
    const { user, status } = props;
    const path = url?.split('?')[0] ?? '';

    // The props are new after each visit, so the same message can show twice in a row.
    useEffect(() => {
        if (status) toast(status);
    }, [props, status]);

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
