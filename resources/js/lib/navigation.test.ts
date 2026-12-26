import { describe, expect, it } from 'vite-plus/test';

import {
    collectionLinks,
    collectionPlace,
    isCollectionPage,
    isCurrentPage,
    isTab,
    mainLinks,
    statisticsLinks,
} from '@/lib/navigation';
import type { User } from '@/types';

const user = (permissions: User['permissions']): User => ({
    id: 1,
    name: 'Demo User',
    email: 'demo@example.com',
    theme: 'system',
    picture: 'icon',
    image: null,
    image_crop: null,
    gravatar: '/profile/gravatar?v=1',
    permissions,
});

describe('mainLinks', () => {
    it('gives an administrator all seven links', () => {
        const admin = user(['manage item types', 'manage entity types', 'manage settings', 'view activity log']);

        expect(mainLinks(admin, true).map(({ href }) => href)).toEqual([
            '/',
            '/statistics',
            '/entities',
            '/item-types',
            '/entity-types',
            '/settings',
            '/activity-log',
        ]);
    });

    it('gives a user without permissions their collection, its statistics and the entities', () => {
        expect(mainLinks(user([]), true).map(({ href }) => href)).toEqual(['/', '/statistics', '/entities']);
    });

    it('leaves the entities out without an entity type', () => {
        expect(mainLinks(user([]), false).map(({ href }) => href)).toEqual(['/', '/statistics']);
    });
});

describe('collectionLinks', () => {
    it('leads to every item, with their total, then to the page of each type, in their order', () => {
        const menu = [
            { plural: 'Records', slug: 'records', count: 2 },
            { plural: 'Books', slug: 'books', count: 5 },
            { plural: 'Films', slug: 'films', count: 0 },
        ];

        expect(collectionLinks(menu, 'All')).toEqual([
            { href: '/', label: 'All', count: 7 },
            { href: '/collection/records', label: 'Records', count: 2 },
            { href: '/collection/books', label: 'Books', count: 5 },
            { href: '/collection/films', label: 'Films', count: 0 },
        ]);
    });

    it('is empty without an item type', () => {
        expect(collectionLinks([], 'All')).toEqual([]);
    });
});

describe('statisticsLinks', () => {
    const menu = [
        { plural: 'Books', slug: 'books', count: 5 },
        { plural: 'Films', slug: 'films', count: 0 },
    ];

    it('keeps the period and the time zone from one tab to another, and nothing else', () => {
        const url = '/statistics/films?period=2025&tz=America%2FToronto&page=2';

        expect(statisticsLinks(menu, 'All', url)).toEqual([
            { href: '/statistics?period=2025&tz=America%2FToronto', label: 'All', count: 5 },
            { href: '/statistics/books?period=2025&tz=America%2FToronto', label: 'Books', count: 5 },
            { href: '/statistics/films?period=2025&tz=America%2FToronto', label: 'Films', count: 0 },
        ]);
        expect(statisticsLinks(menu, 'All', '/statistics')[1].href).toBe('/statistics/books');
    });

    it('is empty without an item', () => {
        expect(statisticsLinks([menu[1]], 'All', '/statistics')).toEqual([]);
    });
});

describe('isTab', () => {
    it('marks the tab of the page, whatever the queries, and not the one above it', () => {
        expect(isTab('/statistics/books?period=all', '/statistics/books?tz=UTC')).toBe(true);
        expect(isTab('/statistics/books', '/statistics')).toBe(false);
    });
});

describe('isCollectionPage', () => {
    it('marks the page of every item and those of the types, and no other', () => {
        expect(isCollectionPage('/?page=2')).toBe(true);
        expect(isCollectionPage('/collection/books?page=2')).toBe(true);
        expect(isCollectionPage('/entities/authors')).toBe(false);
    });
});

describe('collectionPlace', () => {
    it('puts the page of an item under that of its type', () => {
        expect(collectionPlace('/items/01j', { slug: 'books' })).toBe('/collection/books');
        expect(collectionPlace('/item-types', { slug: 'books' })).toBe('/item-types');
        expect(collectionPlace('/items/01j', undefined)).toBe('/items/01j');
    });
});

describe('isCurrentPage', () => {
    it('marks the entities on their page and on the page of a type, not on the entity types', () => {
        expect(isCurrentPage('/entities', '/entities')).toBe(true);
        expect(isCurrentPage('/entities/authors?page=2', '/entities')).toBe(true);
        expect(isCurrentPage('/entity-types', '/entities')).toBe(false);
    });

    it('marks the collection on the home page only', () => {
        expect(isCurrentPage('/', '/')).toBe(true);
        expect(isCurrentPage('/settings', '/')).toBe(false);
    });

    it('ignores the query string', () => {
        expect(isCurrentPage('/activity-log?category=items&page=2', '/activity-log')).toBe(true);
    });

    it('marks a page under the link but not one that only starts the same', () => {
        expect(isCurrentPage('/item-types/3', '/item-types')).toBe(true);
        expect(isCurrentPage('/settings-old', '/settings')).toBe(false);
    });
});
