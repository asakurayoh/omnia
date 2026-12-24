import { describe, expect, it } from 'vite-plus/test';

import { DevToolbarLayout } from '@/layouts/dev-toolbar-layout';
import { GuestLayout } from '@/layouts/auth-layout';
import { appLayout, helpLayout } from '@/layouts/page-layouts';
import type { SharedProps, User } from '@/types';

const signedIn = (user: Partial<User> | null) => ({ auth: { user } }) as SharedProps;

describe('helpLayout', () => {
    it('keeps the header of the other pages mounted for a user, since it is the same layout', () => {
        expect(helpLayout(signedIn({ name: 'Ada' }))).toBe(appLayout);
    });

    it("puts the help in the sign-in pages' frame for a visitor", () => {
        expect(helpLayout(signedIn(null))).toEqual([DevToolbarLayout, GuestLayout]);
    });
});
