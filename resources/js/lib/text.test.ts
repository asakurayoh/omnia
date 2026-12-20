import { describe, expect, it } from 'vite-plus/test';

import { capitalize, lowercaseName } from '@/lib/text';

describe('lowercaseName', () => {
    it('lowers a name but keeps an acronym', () => {
        expect(lowercaseName('Book')).toBe('book');
        expect(lowercaseName('DVD')).toBe('DVD');
    });
});

describe('capitalize', () => {
    it('capitalizes the first letter only', () => {
        expect(capitalize('livre sans titre')).toBe('Livre sans titre');
    });
});
