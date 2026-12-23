import { describe, expect, it } from 'vite-plus/test';

import { authorName } from '@/components/activity-log/author';
import { translator } from '@/lib/i18n';

const t = translator('en');

describe('authorName', () => {
    it('names a user, or says who else it was in brackets', () => {
        const user = { causer_type: 'user', causer_id: '5' };

        expect(authorName(user, 'Camille Roy', t)).toBe('Camille Roy');
        expect(authorName(user, null, t)).toBe('[Deleted user 5]');
        expect(authorName({ causer_type: 'console', causer_id: 'console' }, null, t)).toBe('[Console]');
        expect(authorName({ causer_type: null, causer_id: null }, null, t)).toBe('[Unknown]');
    });
});
