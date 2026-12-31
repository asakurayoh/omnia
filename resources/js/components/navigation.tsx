import { Link } from '@inertiajs/react';
import type { LucideIcon } from 'lucide-react';
import { useId } from 'react';

import { useTranslate } from '@/i18n';
import { cn } from '@/lib/utils';

export interface MenuLink {
    label: string;
    href: string;
    icon?: LucideIcon;
    count?: number;
    current?: boolean;
    children?: readonly MenuLink[];
}

export interface MenuSection {
    title?: string;
    links: readonly MenuLink[];
}

interface Props {
    menu: readonly MenuSection[];
    onNavigate?: () => void;
}

/** The links of the menu, on a computer and in the panel of a phone. They scroll when they don't fit. */
export function Navigation({ menu, onNavigate }: Props) {
    const t = useTranslate();

    return (
        <nav aria-label={t('Menu')} className="flex min-h-0 grow flex-col gap-4 overflow-y-auto px-2.5 py-4">
            {menu.map((section, index) => (
                <Section key={section.title ?? index} section={section} onNavigate={onNavigate} />
            ))}
        </nav>
    );
}

function Section({ section: { title, links }, onNavigate }: { section: MenuSection; onNavigate?: () => void }) {
    const id = useId();

    return (
        <div className="not-first:border-t not-first:border-sidebar-accent not-first:pt-4">
            {title && (
                <h2 id={id} className="px-2.5 pb-1 text-xs font-semibold wrap-anywhere">
                    {title}
                </h2>
            )}
            <Links links={links} labelledBy={title && id} onNavigate={onNavigate} />
        </div>
    );
}

interface LinksProps {
    links: readonly MenuLink[];
    labelledBy?: string;
    indented?: boolean;
    onNavigate?: () => void;
}

function Links({ links, labelledBy, indented = false, onNavigate }: LinksProps) {
    return (
        <ul aria-labelledby={labelledBy}>
            {links.map((link) => (
                <li key={link.href}>
                    <NavigationLink link={link} indented={indented} onNavigate={onNavigate} />
                    {link.children && <Links links={link.children} indented onNavigate={onNavigate} />}
                </li>
            ))}
        </ul>
    );
}

interface NavigationLinkProps {
    link: MenuLink;
    indented?: boolean;
    onNavigate?: () => void;
}

export function NavigationLink({ link, indented = false, onNavigate }: NavigationLinkProps) {
    const { label, href, icon: Icon, count, current } = link;

    return (
        <Link
            href={href}
            onClick={onNavigate}
            aria-current={current ? 'page' : undefined}
            className={cn(
                'relative flex min-h-11 items-center gap-2.5 rounded-md px-2.5 py-1.5 text-sm -outline-offset-2 hover:text-sidebar-strong lg:min-h-8',
                'aria-[current]:bg-sidebar-accent aria-[current]:text-sidebar-strong',
                'aria-[current]:before:absolute aria-[current]:before:inset-y-1.5 aria-[current]:before:left-0 aria-[current]:before:w-[3px] aria-[current]:before:rounded-full aria-[current]:before:bg-brand',
                indented && 'pl-9',
            )}
        >
            {Icon && <Icon aria-hidden="true" className="size-4 shrink-0" />}
            <span className="min-w-0 grow wrap-anywhere">{label}</span>
            {count !== undefined && <span className="text-xs">{count}</span>}
        </Link>
    );
}
