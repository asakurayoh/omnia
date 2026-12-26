import { Link, usePage } from '@inertiajs/react';
import { BotIcon, CircleHelpIcon, LogOutIcon, type LucideIcon, MenuIcon, UserIcon } from 'lucide-react';
import { type ComponentProps, type Key, type ReactElement, type ReactNode, useEffect, useId, useRef } from 'react';

import { Wordmark } from '@/components/logo';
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
import { SegmentedControl, SegmentedControlItem } from '@/components/ui/segmented-control';
import { Separator } from '@/components/ui/separator';
import { Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle, SheetTrigger } from '@/components/ui/sheet';
import { pictureOf, UserAvatar } from '@/components/user-avatar';
import { useMediaQuery } from '@/hooks/use-media-query';
import { useMenuOpen } from '@/hooks/use-menu-open';
import { type TranslationKey, useTranslation } from '@/lib/i18n';
import {
    collectionLinks,
    collectionPlace,
    isCollectionPage,
    isCurrentPage,
    isTab,
    mainLinks,
    statisticsLinks,
} from '@/lib/navigation';
import { saveTheme, type Theme, themes } from '@/lib/theme';
import { cn } from '@/lib/utils';
import type { ItemType, SharedProps, User } from '@/types';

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

type HeaderLink = { href: string; label: string; current: boolean; count?: number; method?: 'post' };

function HeaderButton({ link: { href, label, current } }: { link: HeaderLink }) {
    return (
        <Button variant="ghost" size="sm" render={<Link href={href} aria-current={current ? 'page' : undefined} />}>
            {label}
        </Button>
    );
}

/**
 * The pages of My collection, or of its statistics, under the header from `lg` up. Below, the phone's menu has the
 * first, and a select in the page the others.
 */
function CollectionTabs({ label, links }: { label: string; links: HeaderLink[] }) {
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
        <nav aria-label={label} className="hidden border-b lg:block">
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

/** A row of a panel, which closes it. */
function PanelLink({
    link: { href, label, current, count, method },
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
                'aria-[current=page]:bg-muted h-auto min-h-10 shrink-0 justify-start px-4 py-1.5 text-left text-base wrap-anywhere whitespace-normal aria-[current=page]:font-semibold',
                indented && 'pl-8',
            )}
            render={
                <Link
                    href={href}
                    method={method}
                    as={method && 'button'}
                    aria-current={current ? 'page' : undefined}
                    onClick={onOpen}
                />
            }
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

function PanelSeparator() {
    return (
        <div className="px-4 py-2">
            <Separator />
        </div>
    );
}

/**
 * A panel that a button of the header opens from the right below `lg`: the menu or the account. Its rows scroll under
 * its own header, as high as the application's.
 */
function HeaderPanel({
    trigger,
    title,
    description,
    closeLabel,
    open,
    onOpenChange,
    children,
}: {
    trigger: ReactElement;
    title: string;
    description?: string;
    closeLabel: string;
    open: boolean;
    onOpenChange: (open: boolean) => void;
    children: ReactNode;
}) {
    return (
        <Sheet side="right" open={open} onOpenChange={onOpenChange}>
            {trigger}
            <SheetContent
                closeLabel={closeLabel}
                className="gap-0"
                closeClassName="top-5 right-6 before:absolute before:-inset-3.5"
            >
                <SheetHeader className="h-14 shrink-0 justify-center gap-0 border-b py-0 pr-14 pl-6">
                    <SheetTitle className="truncate">{title}</SheetTitle>
                    {description && <SheetDescription className="truncate">{description}</SheetDescription>}
                </SheetHeader>
                <div className="flex min-h-0 flex-1 flex-col overflow-y-auto px-2 pt-2 pb-4">{children}</div>
            </SheetContent>
        </Sheet>
    );
}

/** The header's links below `lg`. */
function PhoneMenu({
    collection,
    collectionPages,
    links,
    pageKey,
}: {
    collection: HeaderLink;
    collectionPages: HeaderLink[];
    links: HeaderLink[];
    pageKey: Key | null;
}) {
    const t = useTranslation();
    const [open, setOpen] = useMenuOpen(pageKey);
    const close = () => setOpen(false);
    // The page of every item takes the name of the collection, whose types are under it.
    const [everyItem = collection, ...types] = collectionPages;

    return (
        <HeaderPanel
            trigger={
                <SheetTrigger
                    render={<Button variant="ghost" size="icon" className="size-11" />}
                    aria-label={t('nav.menu')}
                >
                    <MenuIcon />
                </SheetTrigger>
            }
            title={t('nav.menu')}
            closeLabel={t('nav.close_menu')}
            open={open}
            onOpenChange={setOpen}
        >
            <nav className="flex flex-col">
                <PanelLink link={{ ...everyItem, label: collection.label }} onOpen={close} />
                {types.length > 0 && (
                    <div role="group" aria-label={collection.label} className="flex flex-col">
                        {types.map((link) => (
                            <PanelLink key={link.href} link={link} onOpen={close} indented />
                        ))}
                    </div>
                )}
                {links.length > 0 && types.length > 0 && <PanelSeparator />}
                {links.map((link) => (
                    <PanelLink key={link.href} link={link} onOpen={close} />
                ))}
            </nav>
        </HeaderPanel>
    );
}

type AccountLink = { href: string; label: TranslationKey; icon: LucideIcon; method?: 'post' };

/** What the avatar opens, in a menu from `lg` up and in a panel below: these, the theme, then logging out. */
function useAccountPages(): AccountLink[] {
    const { hasAssistants } = usePage<SharedProps>().props;

    return [
        { href: '/profile', label: 'nav.profile', icon: UserIcon },
        ...(hasAssistants ? [{ href: '/assistants', label: 'assistants.title', icon: BotIcon } as const] : []),
        { href: '/help', label: 'nav.help', icon: CircleHelpIcon },
    ];
}
const logOut: AccountLink = { href: '/logout', label: 'nav.logout', icon: LogOutIcon, method: 'post' };

function AccountButton({ user, ...props }: { user: User } & Omit<ComponentProps<typeof Button>, 'children'>) {
    const t = useTranslation();

    return (
        <Button
            variant="ghost"
            size="icon"
            aria-label={t('nav.account')}
            {...props}
            className="squircle! lg:translate-y-1"
        >
            <UserAvatar picture={pictureOf(user)} size={32} />
        </Button>
    );
}

function AccountMenuLink({ link: { href, label, icon: Icon, method } }: { link: AccountLink }) {
    const t = useTranslation();

    return (
        <DropdownMenuItem
            render={<Link href={href} method={method} as={method && 'button'} />}
            className={method && 'w-full'}
        >
            <Icon />
            {t(label)}
        </DropdownMenuItem>
    );
}

function AccountMenu({ user, pageKey }: { user: User; pageKey: Key | null }) {
    const pages = useAccountPages();
    const [open, setOpen] = useMenuOpen(pageKey);

    return (
        <DropdownMenu open={open} onOpenChange={setOpen}>
            <DropdownMenuTrigger render={<AccountButton user={user} />} />
            <DropdownMenuContent align="end" className="w-56">
                <DropdownMenuLabel className="flex flex-col">
                    <span className="truncate">{user.name}</span>
                    <span className="text-muted-foreground truncate text-xs font-normal">{user.email}</span>
                </DropdownMenuLabel>
                <DropdownMenuSeparator />
                <DropdownMenuGroup>
                    {pages.map((link) => (
                        <AccountMenuLink key={link.href} link={link} />
                    ))}
                </DropdownMenuGroup>
                <DropdownMenuSeparator />
                <ThemeChoices theme={user.theme} />
                <DropdownMenuSeparator />
                <AccountMenuLink link={logOut} />
            </DropdownMenuContent>
        </DropdownMenu>
    );
}

function AccountPanel({ user, pageKey }: { user: User; pageKey: Key | null }) {
    const { url } = usePage();
    const t = useTranslation();
    const pages = useAccountPages();
    const [open, setOpen] = useMenuOpen(pageKey);
    const themeLabelId = useId();
    const row = ({ href, label, method }: AccountLink) => (
        <PanelLink
            key={href}
            link={{ href, label: t(label), current: isCurrentPage(url, href), method }}
            onOpen={() => setOpen(false)}
        />
    );

    return (
        <HeaderPanel
            trigger={<SheetTrigger render={<AccountButton user={user} />} />}
            title={user.name}
            description={user.email}
            closeLabel={t('nav.close_account')}
            open={open}
            onOpenChange={setOpen}
        >
            {pages.map(row)}
            <div className="flex min-h-10 shrink-0 items-center justify-between gap-2 px-4">
                <span id={themeLabelId} className="font-medium">
                    {t('theme.label')}
                </span>
                <SegmentedControl
                    value={user.theme}
                    onValueChange={(value) => saveTheme(value as Theme)}
                    aria-labelledby={themeLabelId}
                >
                    {themes.map(({ theme, icon: Icon, label }) => (
                        <SegmentedControlItem
                            key={theme}
                            value={theme}
                            aria-label={t(label)}
                            className="h-7 min-w-8 px-2"
                        >
                            <Icon />
                        </SegmentedControlItem>
                    ))}
                </SegmentedControl>
            </div>
            <PanelSeparator />
            {row(logOut)}
        </HeaderPanel>
    );
}

/** `children` is the page, as Inertia renders it. */
export default function AppLayout({ children }: { children: ReactElement }) {
    const {
        props: { auth, collectionMenu, hasEntityTypes, itemType },
        url: address,
    } = usePage<SharedProps & { itemType?: ItemType }>();
    const url = collectionPlace(address, itemType);
    const t = useTranslation();
    const user = auth.user;
    const marked = (link: Omit<HeaderLink, 'current'>): HeaderLink => ({
        ...link,
        current: isCurrentPage(url, link.href),
    });
    const [collection, ...links] = mainLinks(user, hasEntityTypes).map(({ href, label }) =>
        marked({ href, label: t(label) }),
    );
    const onCollection = isCollectionPage(url);
    const collectionPages = collectionLinks(collectionMenu, t('nav.all_items')).map(marked);
    const statisticsPages = isCurrentPage(url, '/statistics')
        ? statisticsLinks(collectionMenu, t('nav.all_items'), url).map((link) => ({
              ...link,
              current: isTab(url, link.href),
          }))
        : [];
    // Unmounted from `lg` up, rather than closed, an open panel disappears without an animation when the window widens.
    const isWide = useMediaQuery('(width >= 64rem)');

    return (
        <div className="flex min-h-svh flex-col">
            <header className="border-b">
                <div className="mx-auto flex h-14 w-full max-w-5xl items-center px-6">
                    {/* The links share the baseline of “mnia”, which is below the center of the header. */}
                    <div className="flex h-8 items-baseline gap-6">
                        <Link href="/">
                            <Wordmark />
                        </Link>
                        <nav className="hidden items-center gap-1 lg:flex">
                            <HeaderButton link={{ ...collection, current: onCollection }} />
                            {links.map((link) => (
                                <HeaderButton key={link.href} link={link} />
                            ))}
                        </nav>
                    </div>
                    <div className="ml-auto flex items-center gap-1">
                        {!isWide && (
                            <PhoneMenu
                                collection={collection}
                                collectionPages={collectionPages}
                                links={links}
                                pageKey={children.key}
                            />
                        )}
                        {user &&
                            (isWide ? (
                                <AccountMenu user={user} pageKey={children.key} />
                            ) : (
                                <AccountPanel user={user} pageKey={children.key} />
                            ))}
                    </div>
                </div>
            </header>
            {onCollection && collectionPages.length > 0 && (
                <CollectionTabs label={collection.label} links={collectionPages} />
            )}
            {statisticsPages.length > 0 && <CollectionTabs label={t('nav.statistics')} links={statisticsPages} />}
            <main className="mx-auto flex w-full max-w-5xl flex-1 flex-col gap-6 p-6">{children}</main>
        </div>
    );
}
