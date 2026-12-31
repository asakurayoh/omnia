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
    /** For a link that changes something, like signing out. */
    method?: 'post';
    children?: readonly MenuLink[];
}

/** A section with a title is a collection: its links are in bold. The others are set apart by a line. */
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
        <nav aria-label={t('Menu')} className="flex min-h-0 grow flex-col gap-3 overflow-y-auto px-2.5 py-4">
            {menu.map((section, index) => (
                <Section
                    key={section.title ?? index}
                    section={section}
                    separated={index > 0 && !(section.title && menu[index - 1].title)}
                    onNavigate={onNavigate}
                />
            ))}
        </nav>
    );
}

interface SectionProps {
    section: MenuSection;
    separated: boolean;
    onNavigate?: () => void;
}

function Section({ section: { title, links }, separated, onNavigate }: SectionProps) {
    const id = useId();

    return (
        <div className={cn(separated && 'border-t border-sidebar-accent pt-3')}>
            {title && (
                <h2
                    id={id}
                    className="px-2.5 pb-1.5 text-xs font-semibold tracking-wide wrap-anywhere text-sidebar-muted"
                >
                    {title}
                </h2>
            )}
            <Links links={links} labelledBy={title && id} strong={title !== undefined} onNavigate={onNavigate} />
        </div>
    );
}

interface LinksProps {
    links: readonly MenuLink[];
    labelledBy?: string;
    strong?: boolean;
    indented?: boolean;
    onNavigate?: () => void;
}

function Links({ links, labelledBy, strong, indented, onNavigate }: LinksProps) {
    return (
        <ul aria-labelledby={labelledBy} className="flex flex-col lg:gap-1">
            {links.map((link) => (
                <li key={link.href} className="flex flex-col lg:gap-1">
                    <NavigationLink link={link} strong={strong} indented={indented} onNavigate={onNavigate} />
                    {link.children && <Links links={link.children} indented onNavigate={onNavigate} />}
                </li>
            ))}
        </ul>
    );
}

/** The attributes of a link that isn't a plain visit: it must be a button, which nobody can open in a new tab. */
export function asButton(method?: 'post') {
    return method && ({ as: 'button', method } as const);
}

interface NavigationLinkProps {
    link: MenuLink;
    strong?: boolean;
    indented?: boolean;
    onNavigate?: () => void;
}

export function NavigationLink({ link, strong, indented, onNavigate }: NavigationLinkProps) {
    const { label, href, icon: Icon, count, current, method } = link;

    return (
        <Link
            href={href}
            {...asButton(method)}
            onClick={onNavigate}
            aria-current={current ? 'page' : undefined}
            className={cn(
                'group relative flex min-h-11 w-full cursor-pointer items-center text-left gap-2.5 rounded-md px-2.5 py-1.5 text-base -outline-offset-2 hover:text-sidebar-strong lg:min-h-8 lg:text-sm',
                'aria-[current]:bg-sidebar-accent aria-[current]:text-sidebar-strong',
                'aria-[current]:before:absolute aria-[current]:before:inset-y-1.5 aria-[current]:before:left-0 aria-[current]:before:w-[3px] aria-[current]:before:rounded-full aria-[current]:before:bg-brand',
                strong && 'font-semibold',
                indented && 'pl-9 text-[15px] lg:text-[13px]',
            )}
        >
            {Icon && <Icon aria-hidden="true" className="size-4 shrink-0" />}
            <span className="min-w-0 grow wrap-anywhere">{label}</span>
            {count !== undefined && (
                <span className="text-xs font-normal text-sidebar-muted group-aria-[current]:text-sidebar-foreground">
                    {count}
                </span>
            )}
        </Link>
    );
}
