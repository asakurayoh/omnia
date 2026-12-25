import { describe, expect, it } from 'vite-plus/test';

import { hasDeleted, rememberDeleted } from '@/hooks/use-deleted-records';

describe('hasDeleted', () => {
    it('finds the pages that still show a record deleted since', () => {
        expect(hasDeleted(['dune', 'foundation'])).toBe(false);
        rememberDeleted(['dune']);

        expect(hasDeleted(['dune', 'foundation'])).toBe(true);
        expect(hasDeleted(['foundation'])).toBe(false);
        expect(hasDeleted([])).toBe(false);
    });
});
