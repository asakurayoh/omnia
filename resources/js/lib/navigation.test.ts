import { describe, expect, it } from 'vite-plus/test';

import { collectionLinks, entityLinks, isCollectionPage, isCurrentPage, mainLinks } from '@/lib/navigation';
import type { User } from '@/types';

const user = (permissions: User['permissions']): User => ({
    id: 1,
    name: 'Demo User',
    email: 'demo@example.com',
    theme: 'system',
    permissions,
});

describe('mainLinks', () => {
    it('gives an administrator all five links', () => {
        const admin = user(['manage item types', 'manage entity types', 'manage settings', 'view activity log']);

        expect(mainLinks(admin).map(({ href }) => href)).toEqual([
            '/',
            '/item-types',
            '/entity-types',
            '/settings',
            '/activity-log',
        ]);
    });

    it('gives a user without permissions their collection only', () => {
        expect(mainLinks(user([])).map(({ href }) => href)).toEqual(['/']);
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

describe('isCollectionPage', () => {
    it('marks the page of every item and those of the types, and no other', () => {
        expect(isCollectionPage('/?page=2')).toBe(true);
        expect(isCollectionPage('/collection/books?page=2')).toBe(true);
        expect(isCollectionPage('/entities/authors')).toBe(false);
    });
});

describe('entityLinks', () => {
    it('leads to the page of each type, in their order', () => {
        const menu = [
            { plural: 'Publishers', slug: 'publishers' },
            { plural: 'Authors', slug: 'authors' },
        ];

        expect(entityLinks(menu)).toEqual([
            { href: '/entities/publishers', label: 'Publishers' },
            { href: '/entities/authors', label: 'Authors' },
        ]);
    });
});

describe('isCurrentPage', () => {
    it('marks the type of a page of entities, not one whose slug only starts the same', () => {
        expect(isCurrentPage('/entities/authors?page=2', '/entities/authors')).toBe(true);
        expect(isCurrentPage('/entities/authors-old', '/entities/authors')).toBe(false);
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
