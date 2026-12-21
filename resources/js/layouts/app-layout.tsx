import { Link, usePage } from '@inertiajs/react';
import { CircleHelpIcon, LogOutIcon, MenuIcon, UserIcon } from 'lucide-react';
import { useId, useState, type ReactNode } from 'react';

import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSegmentedRadioGroup,
    DropdownMenuSegmentedRadioItem,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Sheet, SheetContent, SheetHeader, SheetTitle, SheetTrigger } from '@/components/ui/sheet';
import { useTranslation } from '@/lib/i18n';
import { isCurrentPage, mainLinks } from '@/lib/navigation';
import { saveTheme, type Theme, themes } from '@/lib/theme';
import type { SharedProps } from '@/types';

function initials(name: string): string {
    return name
        .split(/\s+/)
        .slice(0, 2)
        .map((word) => word.charAt(0).toUpperCase())
        .join('');
}

/** The avatar menu's Theme row: icon-only radio items, so the arrow keys reach them, that keep the menu open. */
function ThemeChoices({ theme }: { theme: Theme }) {
    const t = useTranslation();
    const labelId = useId();

    return (
        <div className="flex items-center justify-between gap-2 px-2 py-1">
            <span id={labelId} className="text-sm">
                {t('theme.label')}
            </span>
            <DropdownMenuSegmentedRadioGroup
                value={theme}
                onValueChange={(value) => saveTheme(value as Theme)}
                aria-labelledby={labelId}
            >
                {themes.map(({ theme: option, icon: Icon, label }) => (
                    <DropdownMenuSegmentedRadioItem key={option} value={option} label={t(label)} aria-label={t(label)}>
                        <Icon />
                    </DropdownMenuSegmentedRadioItem>
                ))}
            </DropdownMenuSegmentedRadioGroup>
        </div>
    );
}

export default function AppLayout({ children }: { children: ReactNode }) {
    const {
        props: { appName, auth },
        url,
    } = usePage<SharedProps>();
    const t = useTranslation();
    const user = auth.user;
    const links = mainLinks(user).map((link) => ({ ...link, current: isCurrentPage(url, link.href) }));
    const [menuOpen, setMenuOpen] = useState(false);

    return (
        <div className="flex min-h-svh flex-col">
            <header className="border-b">
                <div className="mx-auto flex h-14 w-full max-w-5xl items-center gap-6 px-6">
                    <Sheet side="left" open={menuOpen} onOpenChange={setMenuOpen}>
                        <SheetTrigger
                            render={<Button variant="ghost" size="icon" className="-ml-2.5 md:hidden" />}
                            aria-label={t('nav.menu')}
                        >
                            <MenuIcon />
                        </SheetTrigger>
                        <SheetContent closeLabel={t('nav.close_menu')}>
                            <SheetHeader className="h-14 justify-center border-b px-6">
                                <SheetTitle>{appName}</SheetTitle>
                            </SheetHeader>
                            <nav className="flex flex-col gap-1 px-2">
                                {links.map(({ href, label, current }) => (
                                    <Button
                                        key={href}
                                        variant="ghost"
                                        className="aria-[current=page]:bg-muted h-11 justify-start px-4 text-base aria-[current=page]:font-semibold"
                                        render={
                                            <Link
                                                href={href}
                                                aria-current={current ? 'page' : undefined}
                                                onClick={() => setMenuOpen(false)}
                                            />
                                        }
                                    >
                                        {t(label)}
                                    </Button>
                                ))}
                            </nav>
                        </SheetContent>
                    </Sheet>
                    <Link href="/" className="min-w-0 truncate font-semibold">
                        {appName}
                    </Link>
                    <nav className="hidden flex-1 items-center gap-1 md:flex">
                        {links.map(({ href, label, current }) => (
                            <Button
                                key={href}
                                variant="ghost"
                                size="sm"
                                render={<Link href={href} aria-current={current ? 'page' : undefined} />}
                            >
                                {t(label)}
                            </Button>
                        ))}
                    </nav>
                    {user && (
                        <DropdownMenu>
                            <DropdownMenuTrigger
                                render={<Button variant="ghost" size="icon" className="ml-auto rounded-full" />}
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
                                </DropdownMenuGroup>
                                <DropdownMenuSeparator />
                                <ThemeChoices theme={user.theme} />
                                <DropdownMenuSeparator />
                                <DropdownMenuItem
                                    render={<Link href="/logout" method="post" as="button" />}
                                    className="w-full"
                                >
                                    <LogOutIcon />
                                    {t('nav.logout')}
                                </DropdownMenuItem>
                            </DropdownMenuContent>
                        </DropdownMenu>
                    )}
                </div>
            </header>
            <main className="mx-auto flex w-full max-w-5xl flex-1 flex-col gap-6 p-6">{children}</main>
        </div>
    );
}
