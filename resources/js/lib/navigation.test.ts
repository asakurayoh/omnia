import { describe, expect, it } from 'vite-plus/test';

import { isCurrentPage, mainLinks } from '@/lib/navigation';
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

describe('isCurrentPage', () => {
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
