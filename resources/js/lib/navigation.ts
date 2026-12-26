import { totalOf } from '@/lib/statistics';
import type { TranslationKey } from '@/lib/i18n';
import type { CollectionMenuEntry, Permission, User } from '@/types';

export type NavLink = { href: string; label: TranslationKey };

const links: (NavLink & { permission?: Permission; needsEntityTypes?: boolean })[] = [
    { href: '/', label: 'nav.collection' },
    { href: '/statistics', label: 'nav.statistics' },
    { href: '/entities', label: 'nav.entities', needsEntityTypes: true },
    { href: '/item-types', label: 'nav.item_types', permission: 'manage item types' },
    { href: '/entity-types', label: 'nav.entity_types', permission: 'manage entity types' },
    { href: '/settings', label: 'nav.settings', permission: 'manage settings' },
    { href: '/activity-log', label: 'nav.activity', permission: 'view activity log' },
];

/** The header's links that the user may open; Entities leads nowhere useful without an entity type. */
export function mainLinks(user: User | null, hasEntityTypes: boolean): NavLink[] {
    return links
        .filter(({ needsEntityTypes }) => !needsEntityTypes || hasEntityTypes)
        .filter(({ permission }) => !permission || user?.permissions.includes(permission))
        .map(({ href, label }) => ({ href, label }));
}

type CountedLink = { href: string; label: string; count: number };

/**
 * The links to the collection's pages, for its tabs and its group in the phone's menu: every item, named `all`, then
 * each item type under its plural name, with how many items of it the user has. None without an item type.
 */
export function collectionLinks(menu: CollectionMenuEntry[], all: string): CountedLink[] {
    if (menu.length === 0) return [];

    return [
        { href: '/', label: all, count: totalOf(menu) },
        ...menu.map(({ plural, slug, count }) => ({ href: `/collection/${slug}`, label: plural, count })),
    ];
}

/**
 * The links to the statistics of every item, then of each item type, the same way, from the page at `url`: they keep its
 * period and its time zone. None without an item.
 */
export function statisticsLinks(menu: CollectionMenuEntry[], all: string, url: string): CountedLink[] {
    const total = totalOf(menu);
    if (total === 0) return [];

    const current = new URLSearchParams(url.split('?')[1]);
    const kept = new URLSearchParams([...current].filter(([name]) => name === 'period' || name === 'tz'));
    const query = kept.size > 0 ? `?${kept}` : '';

    return [
        { href: `/statistics${query}`, label: all, count: total },
        ...menu.map(({ plural, slug, count }) => ({ href: `/statistics/${slug}${query}`, label: plural, count })),
    ];
}

/** Whether `href` is the page at `url`, or a page under it; the query string, like the activity log's filters, doesn't count. */
export function isCurrentPage(url: string, href: string): boolean {
    const path = pathOf(url);

    return href === '/' ? path === '/' : path === href || path.startsWith(`${href}/`);
}

/** Whether the page at `url` is the one of a tab, not one under it: its query, like the period, doesn't count. */
export function isTab(url: string, href: string): boolean {
    return pathOf(url) === pathOf(href);
}

/** An address without its query string. */
export function pathOf(address: string): string {
    return address.split(/[?#]/)[0];
}

/** The place in the collection of the page at `url`: that of an item is under the page of its type. */
export function collectionPlace(url: string, itemType: { slug: string } | undefined): string {
    return itemType && isCurrentPage(url, '/items') ? `/collection/${itemType.slug}` : url;
}

/** Whether the page at `url` is one of the collection's: every item, or those of a type. */
export function isCollectionPage(url: string): boolean {
    return isCurrentPage(url, '/') || isCurrentPage(url, '/collection');
}
