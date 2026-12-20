import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import AppLayout from '@/layouts/app-layout';
import { GuestLayout } from '@/layouts/auth-layout';
import type { SharedProps } from '@/types';

/** The help reads signed in or not: in the application for users, in the sign-in pages' frame for visitors. */
export default function HelpLayout({ children }: { children: ReactNode }) {
    const { auth } = usePage<SharedProps>().props;

    return auth.user ? <AppLayout>{children}</AppLayout> : <GuestLayout>{children}</GuestLayout>;
}
