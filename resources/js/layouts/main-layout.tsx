import { usePage } from '@inertiajs/react';
import { HomeIcon, LogOutIcon, UserIcon } from 'lucide-react';
import type { ReactNode } from 'react';

import { useAddresses } from '@/hooks/use-addresses';
import { useTranslate } from '@/i18n';
import { AppLayout } from '@/layouts/app-layout';

/** A page of the main site, for someone who is signed in. */
export function MainLayout({ children }: { children: ReactNode }) {
    const t = useTranslate();
    const { profile, signOut } = useAddresses();
    const { url, props } = usePage<{ user: { name: string } }>();

    const menu = [
        { links: [{ label: t('Home page'), href: '/', icon: HomeIcon, current: url?.split('?')[0] === '/' }] },
    ];
    const account = {
        name: props.user.name,
        links: [
            { label: t('My profile'), href: profile, icon: UserIcon },
            { label: t('Sign out'), href: signOut, icon: LogOutIcon, method: 'post' as const },
        ],
    };

    return (
        <AppLayout menu={menu} account={account}>
            {children}
        </AppLayout>
    );
}
