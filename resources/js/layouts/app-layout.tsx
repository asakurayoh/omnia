import { Link, usePage } from '@inertiajs/react';
import { CircleHelpIcon, LogOutIcon, UserIcon } from 'lucide-react';
import type { ReactNode } from 'react';

import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Toaster } from '@/components/ui/sonner';
import { useTranslation } from '@/lib/i18n';
import type { SharedProps } from '@/types';

function initials(name: string): string {
    return name
        .split(/\s+/)
        .slice(0, 2)
        .map((word) => word.charAt(0).toUpperCase())
        .join('');
}

export default function AppLayout({ children }: { children: ReactNode }) {
    const { appName, auth } = usePage<SharedProps>().props;
    const t = useTranslation();
    const user = auth.user;

    return (
        <div className="flex min-h-svh flex-col">
            <header className="border-b">
                <div className="mx-auto flex h-14 w-full max-w-5xl items-center gap-6 px-6">
                    <Link href="/" className="font-semibold">
                        {appName}
                    </Link>
                    <nav className="flex flex-1 items-center gap-1">
                        <Button variant="ghost" size="sm" render={<Link href="/" />}>
                            {t('nav.collection')}
                        </Button>
                        {user?.permissions.includes('manage item types') && (
                            <Button variant="ghost" size="sm" render={<Link href="/item-types" />}>
                                {t('nav.item_types')}
                            </Button>
                        )}
                        {user?.permissions.includes('manage settings') && (
                            <Button variant="ghost" size="sm" render={<Link href="/settings" />}>
                                {t('nav.settings')}
                            </Button>
                        )}
                        {user?.permissions.includes('view activity log') && (
                            <Button variant="ghost" size="sm" render={<Link href="/activity-log" />}>
                                {t('nav.activity')}
                            </Button>
                        )}
                    </nav>
                    {user && (
                        <DropdownMenu>
                            <DropdownMenuTrigger
                                render={<Button variant="ghost" size="icon" className="rounded-full" />}
                            >
                                <Avatar>
                                    <AvatarFallback>{initials(user.name)}</AvatarFallback>
                                </Avatar>
                            </DropdownMenuTrigger>
                            <DropdownMenuContent align="end" className="w-56">
                                <DropdownMenuLabel className="flex flex-col">
                                    <span className="truncate">{user.name}</span>
                                    <span className="text-muted-foreground truncate text-xs font-normal">
                                        {user.email}
                                    </span>
                                </DropdownMenuLabel>
                                <DropdownMenuSeparator />
                                <DropdownMenuGroup>
                                    <DropdownMenuItem render={<Link href="/profile" />}>
                                        <UserIcon />
                                        {t('nav.profile')}
                                    </DropdownMenuItem>
                                    <DropdownMenuItem render={<Link href="/help" />}>
                                        <CircleHelpIcon />
                                        {t('nav.help')}
                                    </DropdownMenuItem>
                                    <DropdownMenuItem
                                        render={<Link href="/logout" method="post" as="button" />}
                                        className="w-full"
                                    >
                                        <LogOutIcon />
                                        {t('nav.logout')}
                                    </DropdownMenuItem>
                                </DropdownMenuGroup>
                            </DropdownMenuContent>
                        </DropdownMenu>
                    )}
                </div>
            </header>
            <main className="mx-auto flex w-full max-w-5xl flex-1 flex-col gap-6 p-6">{children}</main>
            <Toaster />
        </div>
    );
}
