import type { TranslationKey } from '@/lib/i18n';
import type { CollectionMenuEntry, EntityMenuEntry, Permission, User } from '@/types';

export type NavLink = { href: string; label: TranslationKey };

const links: (NavLink & { permission?: Permission })[] = [
    { href: '/', label: 'nav.collection' },
    { href: '/item-types', label: 'nav.item_types', permission: 'manage item types' },
    { href: '/entity-types', label: 'nav.entity_types', permission: 'manage entity types' },
    { href: '/settings', label: 'nav.settings', permission: 'manage settings' },
    { href: '/activity-log', label: 'nav.activity', permission: 'view activity log' },
];

/** The header's links that the user may open. */
export function mainLinks(user: User | null): NavLink[] {
    return links
        .filter(({ permission }) => !permission || user?.permissions.includes(permission))
        .map(({ href, label }) => ({ href, label }));
}

/**
 * The links to the collection's pages, for its tabs and its group in the phone's menu: every item, named `all`, then
 * each item type under its plural name, with how many items of it the user has. None without an item type.
 */
export function collectionLinks(
    menu: CollectionMenuEntry[],
    all: string,
): { href: string; label: string; count: number }[] {
    if (menu.length === 0) return [];

    return [
        { href: '/', label: all, count: menu.reduce((total, { count }) => total + count, 0) },
        ...menu.map(({ plural, slug, count }) => ({ href: `/collection/${slug}`, label: plural, count })),
    ];
}

/** The links of the Entities menu: the page of each entity type, under its plural name. */
export function entityLinks(menu: EntityMenuEntry[]): { href: string; label: string }[] {
    return menu.map(({ plural, slug }) => ({ href: `/entities/${slug}`, label: plural }));
}

/** Whether `href` is the page at `url`, or a page under it; the query string, like the activity log's filters, doesn't count. */
export function isCurrentPage(url: string, href: string): boolean {
    const path = url.split(/[?#]/)[0];

    return href === '/' ? path === '/' : path === href || path.startsWith(`${href}/`);
}

/** Whether the page at `url` is one of the collection's: every item, or those of a type. */
export function isCollectionPage(url: string): boolean {
    return isCurrentPage(url, '/') || isCurrentPage(url, '/collection');
}
