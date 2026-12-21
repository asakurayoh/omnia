import { Link, usePage } from '@inertiajs/react';
import { ChevronDownIcon, CircleHelpIcon, LogOutIcon, MenuIcon, UserIcon } from 'lucide-react';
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
import { Separator } from '@/components/ui/separator';
import { Sheet, SheetContent, SheetHeader, SheetTitle, SheetTrigger } from '@/components/ui/sheet';
import { useTranslation } from '@/lib/i18n';
import { entityLinks, isCurrentPage, mainLinks } from '@/lib/navigation';
import { saveTheme, type Theme, themes } from '@/lib/theme';
import { cn } from '@/lib/utils';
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

type HeaderLink = { href: string; label: string; current: boolean };

function HeaderButton({ link: { href, label, current } }: { link: HeaderLink }) {
    return (
        <Button variant="ghost" size="sm" render={<Link href={href} aria-current={current ? 'page' : undefined} />}>
            {label}
        </Button>
    );
}

/** The header's menu of the entity types. */
function EntitiesMenu({ entities }: { entities: HeaderLink[] }) {
    const t = useTranslation();

    return (
        <DropdownMenu>
            <DropdownMenuTrigger render={<Button variant="ghost" size="sm" className="data-open:bg-accent" />}>
                {t('nav.entities')}
                <ChevronDownIcon />
            </DropdownMenuTrigger>
            <DropdownMenuContent align="start" className="max-w-72 min-w-48">
                {entities.map(({ href, label, current }) => (
                    <DropdownMenuItem
                        key={href}
                        render={<Link href={href} aria-current={current ? 'page' : undefined} />}
                        className="wrap-anywhere aria-[current=page]:font-semibold"
                    >
                        {label}
                    </DropdownMenuItem>
                ))}
            </DropdownMenuContent>
        </DropdownMenu>
    );
}

/** A link of the phone menu, which closes it. */
function SheetLink({
    link: { href, label, current },
    onOpen,
    indented,
}: {
    link: HeaderLink;
    onOpen: () => void;
    indented?: boolean;
}) {
    return (
        <Button
            variant="ghost"
            className={cn(
                'aria-[current=page]:bg-muted h-auto min-h-11 justify-start px-4 text-left text-base wrap-anywhere whitespace-normal aria-[current=page]:font-semibold',
                indented && 'pl-8',
            )}
            render={<Link href={href} aria-current={current ? 'page' : undefined} onClick={onOpen} />}
        >
            {label}
        </Button>
    );
}

export default function AppLayout({ children }: { children: ReactNode }) {
    const {
        props: { appName, auth, entityMenu },
        url,
    } = usePage<SharedProps>();
    const t = useTranslation();
    const user = auth.user;
    const marked = (link: Omit<HeaderLink, 'current'>) => ({ ...link, current: isCurrentPage(url, link.href) });
    // The Entities menu goes after the first link, My collection.
    const [collection, ...links] = mainLinks(user).map(({ href, label }) => marked({ href, label: t(label) }));
    const entities = entityLinks(entityMenu).map(marked);
    const [menuOpen, setMenuOpen] = useState(false);
    const closeMenu = () => setMenuOpen(false);
    const entitiesId = useId();

    return (
        <div className="flex min-h-svh flex-col">
            <header className="border-b">
                <div className="mx-auto flex h-14 w-full max-w-5xl items-center gap-6 px-6">
                    <Sheet side="left" open={menuOpen} onOpenChange={setMenuOpen}>
                        <SheetTrigger
                            render={<Button variant="ghost" size="icon" className="-ml-2.5 lg:hidden" />}
                            aria-label={t('nav.menu')}
                        >
                            <MenuIcon />
                        </SheetTrigger>
                        <SheetContent closeLabel={t('nav.close_menu')}>
                            <SheetHeader className="h-14 justify-center border-b px-6">
                                <SheetTitle>{appName}</SheetTitle>
                            </SheetHeader>
                            <nav className="flex min-h-0 flex-1 flex-col gap-1 overflow-y-auto px-2 pb-4">
                                <SheetLink link={collection} onOpen={closeMenu} />
                                {entities.length > 0 && (
                                    <>
                                        <div role="group" aria-labelledby={entitiesId} className="flex flex-col gap-1">
                                            <span
                                                id={entitiesId}
                                                className="text-muted-foreground px-4 pt-3 pb-1 text-sm font-medium"
                                            >
                                                {t('nav.entities')}
                                            </span>
                                            {entities.map((link) => (
                                                <SheetLink key={link.href} link={link} onOpen={closeMenu} indented />
                                            ))}
                                        </div>
                                        <div className="px-4 py-2">
                                            <Separator />
                                        </div>
                                    </>
                                )}
                                {links.map((link) => (
                                    <SheetLink key={link.href} link={link} onOpen={closeMenu} />
                                ))}
                            </nav>
                        </SheetContent>
                    </Sheet>
                    <Link href="/" className="min-w-0 truncate font-semibold">
                        {appName}
                    </Link>
                    <nav className="hidden flex-1 items-center gap-1 lg:flex">
                        <HeaderButton link={collection} />
                        {entities.length > 0 && <EntitiesMenu entities={entities} />}
                        {links.map((link) => (
                            <HeaderButton key={link.href} link={link} />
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
