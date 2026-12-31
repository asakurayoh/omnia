import { usePage } from '@inertiajs/react';
import { HomeIcon, LayoutGridIcon, SettingsIcon } from 'lucide-react';
import type { ReactNode } from 'react';

import { useAccount } from '@/hooks/use-account';
import { useAddresses } from '@/hooks/use-addresses';
import { useFlashToast } from '@/hooks/use-flash-toast';
import { useTranslate } from '@/i18n';
import { AppLayout } from '@/layouts/app-layout';

/** A page of the main site, for someone who is signed in. */
export function MainLayout({ children }: { children: ReactNode }) {
    const t = useTranslate();
    const { adminSpaces, adminInstallation } = useAddresses();
    const { url } = usePage();
    const path = url?.split('?')[0] ?? '';
    const account = useAccount();
    useFlashToast();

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

    return (
        <AppLayout menu={menu} account={account}>
            {children}
        </AppLayout>
    );
}
