import { describe, expect, it } from 'vite-plus/test';

import { countText } from '@/components/items/item-title';
import { translator } from '@/lib/i18n';

describe('countText', () => {
    it('puts only 1 in the singular in English', () => {
        const type = { singular: 'Studio', plural: 'Studios' };
        const t = translator('en');

        expect(countText(type, 0, t)).toBe('0 studios');
        expect(countText(type, 1, t)).toBe('1 studio');
        expect(countText(type, 18, t)).toBe('18 studios');
    });

    it('puts 0 and 1 in the singular in French', () => {
        const type = { singular: 'Auteur', plural: 'Auteurs' };
        const t = translator('fr');

        expect(countText(type, 0, t)).toBe('0 auteur');
        expect(countText(type, 1, t)).toBe('1 auteur');
        expect(countText(type, 18, t)).toBe('18 auteurs');
    });
});
