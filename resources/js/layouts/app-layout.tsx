import { Link } from '@inertiajs/react';
import { ChevronsUpDownIcon, type LucideIcon, MenuIcon, UserIcon } from 'lucide-react';
import { type ReactNode, useState } from 'react';

import { asButton, type MenuSection, Navigation, NavigationLink } from '@/components/navigation';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Sheet, SheetContent, SheetTrigger } from '@/components/ui/sheet';
import { Toaster } from '@/components/ui/toaster';
import { VisitBanner } from '@/components/visit-banner';
import { Wordmark } from '@/components/wordmark';
import { useBreakpointChange } from '@/hooks/use-breakpoint';
import { useNavigation } from '@/hooks/use-navigation';
import { useTranslate } from '@/i18n';

export interface Account {
    name: string;
    links: readonly { label: string; href: string; icon: LucideIcon; method?: 'post' }[];
}

interface Props {
    menu: readonly MenuSection[];
    account: Account;
    children: ReactNode;
}

/** A page with the menu: at the left on a computer, in panels on a phone or a tablet. */
export function AppLayout({ menu, account, children }: Props) {
    const t = useTranslate();

    return (
        <>
            <a
                href="#content"
                className="z-50 rounded-md bg-card font-semibold not-focus:sr-only focus:fixed focus:top-2 focus:left-2 focus:px-4 focus:py-3"
            >
                {t('Skip to content')}
            </a>

            <aside className="fixed inset-y-0 left-0 hidden w-64 flex-col bg-sidebar text-sidebar-foreground [--ring:var(--sidebar-ring)] lg:flex">
                <div className="px-5 pt-6 pb-4 text-sidebar-strong">
                    <Wordmark />
                </div>
                <Navigation menu={menu} />
                <AccountMenu account={account} />
            </aside>

            {/* On a phone held sideways, only the banner of a visit stays, not the header. */}
            <div className="sticky top-0 z-40 lg:ml-64 max-lg:not-focus-within:has-data-visit:[@media(max-height:30rem)]:-top-14">
                <header className="flex h-14 items-center justify-between border-b bg-background px-4 lg:hidden">
                    <Wordmark />
                    <div className="flex gap-1">
                        <Panel label={t('Menu')} icon={MenuIcon}>
                            {(close) => <Navigation menu={menu} onNavigate={close} />}
                        </Panel>
                        <Panel label={t('Account')} title={account.name} icon={UserIcon}>
                            {(close) => (
                                <ul className="min-h-0 grow overflow-y-auto px-2.5 py-4">
                                    {account.links.map((link) => (
                                        <li key={link.href}>
                                            <NavigationLink link={link} onNavigate={close} />
                                        </li>
                                    ))}
                                </ul>
                            )}
                        </Panel>
                    </div>
                </header>
                <VisitBanner />
            </div>

            <div className="lg:pl-64">
                <main id="content" tabIndex={-1} className="mx-auto max-w-[1120px] p-4 outline-none lg:p-8">
                    {children}
                </main>
            </div>

            <Toaster />
        </>
    );
}

/** Whether a panel or a menu is open. */
function useOpen() {
    const [open, setOpen] = useState(false);
    const close = () => setOpen(false);

    // Its button exists only on a phone, or only on a computer.
    useBreakpointChange(close);
    // The Back button works while it is open.
    useNavigation(close);

    return { open, setOpen, close };
}

interface PanelProps {
    label: string;
    title?: string;
    icon: LucideIcon;
    children: (close: () => void) => ReactNode;
}

function Panel({ label, title = label, icon: Icon, children }: PanelProps) {
    const { open, setOpen, close } = useOpen();

    return (
        <Sheet open={open} onOpenChange={setOpen}>
            <SheetTrigger asChild>
                <Button variant="ghost" size="icon" aria-label={label} className="[&_svg]:size-5">
                    <Icon />
                </Button>
            </SheetTrigger>
            <SheetContent title={title}>{children(close)}</SheetContent>
        </Sheet>
    );
}

function AccountMenu({ account }: { account: Account }) {
    const { open, setOpen } = useOpen();

    return (
        <DropdownMenu open={open} onOpenChange={setOpen}>
            <DropdownMenuTrigger className="flex min-h-12 cursor-pointer items-center gap-2.5 border-t border-sidebar-accent px-5 py-2 text-left text-sm -outline-offset-2 hover:text-sidebar-strong">
                <UserIcon aria-hidden="true" className="size-4 shrink-0" />
                <span className="min-w-0 grow wrap-anywhere">{account.name}</span>
                <ChevronsUpDownIcon aria-hidden="true" className="size-4 shrink-0" />
            </DropdownMenuTrigger>
            <DropdownMenuContent side="top" className="w-59">
                {account.links.map(({ label, href, icon: Icon, method }) => (
                    <DropdownMenuItem key={href} asChild>
                        <Link href={href} {...asButton(method)} className="w-full text-left">
                            <Icon aria-hidden="true" />
                            {label}
                        </Link>
                    </DropdownMenuItem>
                ))}
            </DropdownMenuContent>
        </DropdownMenu>
    );
}
