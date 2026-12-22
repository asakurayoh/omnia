import { Link, usePage } from '@inertiajs/react';
import { ChevronDownIcon, CircleHelpIcon, LogOutIcon, MenuIcon, UserIcon } from 'lucide-react';
import { type Key, type ReactElement, useEffect, useId, useRef } from 'react';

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
import { useMediaQuery } from '@/hooks/use-media-query';
import { useMenuOpen } from '@/hooks/use-menu-open';
import { useTranslation } from '@/lib/i18n';
import { collectionLinks, entityLinks, isCollectionPage, isCurrentPage, mainLinks } from '@/lib/navigation';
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

type HeaderLink = { href: string; label: string; current: boolean; count?: number };

function HeaderButton({ link: { href, label, current } }: { link: HeaderLink }) {
    return (
        <Button variant="ghost" size="sm" render={<Link href={href} aria-current={current ? 'page' : undefined} />}>
            {label}
        </Button>
    );
}

/** The pages of My collection, under the header from `lg` up; below, the phone's menu has them. */
function CollectionTabs({ links }: { links: HeaderLink[] }) {
    const t = useTranslation();
    const row = useRef<HTMLDivElement>(null);
    const current = links.find((link) => link.current)?.href;

    // Too many types for the width scroll within the row: it opens on the current one, also once it shows, when the
    // window widens to `lg`.
    useEffect(() => {
        const element = row.current;
        if (!element) return;

        const observer = new ResizeObserver(() => {
            const tab = element.querySelector<HTMLElement>('[aria-current=page]');
            if (tab) element.scrollLeft = tab.offsetLeft - (element.clientWidth - tab.offsetWidth) / 2;
        });
        observer.observe(element);

        return () => observer.disconnect();
    }, [current]);

    return (
        <nav aria-label={t('nav.collection')} className="hidden border-b lg:block">
            <div className="mx-auto max-w-5xl px-6">
                <div ref={row} className="relative flex overflow-x-auto [scrollbar-width:thin]">
                    {links.map(({ href, label, current, count }) => (
                        <Link
                            key={href}
                            href={href}
                            aria-current={current ? 'page' : undefined}
                            className="text-muted-foreground hover:text-foreground aria-[current=page]:border-foreground aria-[current=page]:text-foreground focus-visible:ring-ring/50 flex h-10.5 shrink-0 items-center gap-2 border-b-2 border-transparent px-3 text-sm font-medium whitespace-nowrap transition-colors outline-none focus-visible:ring-[3px] focus-visible:ring-inset"
                        >
                            {label} <span className="text-muted-foreground text-xs font-normal">{count}</span>
                        </Link>
                    ))}
                </div>
            </div>
        </nav>
    );
}

/** The header's menu of the entity types. */
function EntitiesMenu({ entities, pageKey }: { entities: HeaderLink[]; pageKey: Key | null }) {
    const t = useTranslation();
    const [open, setOpen] = useMenuOpen(pageKey);

    return (
        <DropdownMenu open={open} onOpenChange={setOpen}>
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
    link: { href, label, current, count },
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
            {count !== undefined && (
                <>
                    {' '}
                    <span className="text-muted-foreground ml-auto text-sm font-normal">{count}</span>
                </>
            )}
        </Button>
    );
}

/** A heading of the phone menu, with its links under it. */
function SheetGroup({ label, links, onOpen }: { label: string; links: HeaderLink[]; onOpen: () => void }) {
    const labelId = useId();

    return (
        <div role="group" aria-labelledby={labelId} className="flex flex-col gap-1">
            <span id={labelId} className="text-muted-foreground px-4 pt-3 pb-1 text-sm font-medium">
                {label}
            </span>
            {links.map((link) => (
                <SheetLink key={link.href} link={link} onOpen={onOpen} indented />
            ))}
        </div>
    );
}

/** The menu that holds the header's links below `lg`. */
function PhoneMenu({
    appName,
    collection,
    collectionPages,
    entities,
    links,
    pageKey,
}: {
    appName: string;
    collection: HeaderLink;
    collectionPages: HeaderLink[];
    entities: HeaderLink[];
    links: HeaderLink[];
    pageKey: Key | null;
}) {
    const t = useTranslation();
    const [open, setOpen] = useMenuOpen(pageKey);
    const close = () => setOpen(false);

    return (
        <Sheet side="left" open={open} onOpenChange={setOpen}>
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
                    {collectionPages.length > 0 ? (
                        <SheetGroup label={collection.label} links={collectionPages} onOpen={close} />
                    ) : (
                        <SheetLink link={collection} onOpen={close} />
                    )}
                    {entities.length > 0 && <SheetGroup label={t('nav.entities')} links={entities} onOpen={close} />}
                    {links.length > 0 && (collectionPages.length > 0 || entities.length > 0) && (
                        <div className="px-4 py-2">
                            <Separator />
                        </div>
                    )}
                    {links.map((link) => (
                        <SheetLink key={link.href} link={link} onOpen={close} />
                    ))}
                </nav>
            </SheetContent>
        </Sheet>
    );
}

/** `children` is the page, as Inertia renders it. */
export default function AppLayout({ children }: { children: ReactElement }) {
    const {
        props: { appName, auth, collectionMenu, entityMenu },
        url,
    } = usePage<SharedProps>();
    const t = useTranslation();
    const user = auth.user;
    const marked = (link: Omit<HeaderLink, 'current'>): HeaderLink => ({
        ...link,
        current: isCurrentPage(url, link.href),
    });
    // The Entities menu goes after the first link, My collection.
    const [collection, ...links] = mainLinks(user).map(({ href, label }) => marked({ href, label: t(label) }));
    const onCollection = isCollectionPage(url);
    const collectionPages = collectionLinks(collectionMenu, t('nav.all_items')).map(marked);
    const entities = entityLinks(entityMenu).map(marked);
    const [avatarMenuOpen, setAvatarMenuOpen] = useMenuOpen(children.key);
    // Unmounted from `lg` up, rather than closed, an open menu disappears without an animation when the window widens.
    const isWide = useMediaQuery('(width >= 64rem)');

    return (
        <div className="flex min-h-svh flex-col">
            <header className="border-b">
                <div className="mx-auto flex h-14 w-full max-w-5xl items-center gap-6 px-6">
                    {!isWide && (
                        <PhoneMenu
                            appName={appName}
                            collection={collection}
                            collectionPages={collectionPages}
                            entities={entities}
                            links={links}
                            pageKey={children.key}
                        />
                    )}
                    <Link href="/" className="min-w-0 truncate font-semibold">
                        {appName}
                    </Link>
                    <nav className="hidden flex-1 items-center gap-1 lg:flex">
                        <HeaderButton link={{ ...collection, current: onCollection }} />
                        {entities.length > 0 && <EntitiesMenu entities={entities} pageKey={children.key} />}
                        {links.map((link) => (
                            <HeaderButton key={link.href} link={link} />
                        ))}
                    </nav>
                    {user && (
                        <DropdownMenu open={avatarMenuOpen} onOpenChange={setAvatarMenuOpen}>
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
            {onCollection && collectionPages.length > 0 && <CollectionTabs links={collectionPages} />}
            <main className="mx-auto flex w-full max-w-5xl flex-1 flex-col gap-6 p-6">{children}</main>
        </div>
    );
}
