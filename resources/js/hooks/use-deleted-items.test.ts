import { describe, expect, it } from 'vite-plus/test';

import { hasDeleted, rememberDeleted } from '@/hooks/use-deleted-items';

describe('hasDeleted', () => {
    it('finds the pages that still show an item deleted since', () => {
        expect(hasDeleted(['dune', 'foundation'])).toBe(false);
        rememberDeleted(['dune']);

        expect(hasDeleted(['dune', 'foundation'])).toBe(true);
        expect(hasDeleted(['foundation'])).toBe(false);
        expect(hasDeleted([])).toBe(false);
    });
});
