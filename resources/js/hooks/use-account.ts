import { usePage } from '@inertiajs/react';
import { ArrowLeftRightIcon, LogOutIcon, ShieldIcon, UserIcon } from 'lucide-react';

import { useAddresses } from '@/hooks/use-addresses';
import { useTranslate } from '@/i18n';
import type { Account } from '@/layouts/app-layout';

/** The account menu of someone who is signed in, with the links of the place where they are. */
export function useAccount(links: Account['links'] = []): Account {
    const t = useTranslate();
    const { profile, signOut, adminSpaces } = useAddresses();
    const { user, hasSeveralSpaces } = usePage<{
        user: { name: string; superadmin: boolean };
        hasSeveralSpaces: boolean;
    }>().props;

    return {
        name: user.name,
        links: [
            { label: t('My profile'), href: profile, icon: UserIcon },
            ...(user.superadmin ? [{ label: t('Administration'), href: adminSpaces, icon: ShieldIcon }] : []),
            ...(hasSeveralSpaces ? [{ label: t('Change space'), href: '/', icon: ArrowLeftRightIcon }] : []),
            ...links,
            { label: t('Sign out'), href: signOut, icon: LogOutIcon, method: 'post' },
        ],
    };
}
