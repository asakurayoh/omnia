import { describe, expect, it } from 'vite-plus/test';

import { shownTheme } from '@/lib/theme';

describe('shownTheme', () => {
    it('keeps a light or dark user theme whatever the device prefers', () => {
        expect(shownTheme('light', null, true)).toBe('light');
        expect(shownTheme('dark', null, false)).toBe('dark');
    });

    it('follows the device for a user on System', () => {
        expect(shownTheme('system', null, true)).toBe('dark');
        expect(shownTheme('system', null, false)).toBe('light');
    });

    it('ignores the theme stored in the browser while someone is signed in', () => {
        expect(shownTheme('system', 'dark', false)).toBe('light');
        expect(shownTheme('light', 'dark', true)).toBe('light');
    });

    it('follows the device when signed out', () => {
        expect(shownTheme(null, null, true)).toBe('dark');
        expect(shownTheme(null, null, false)).toBe('light');
    });

    it('uses a theme the dev toolbar forced when signed out', () => {
        expect(shownTheme(null, 'dark', false)).toBe('dark');
        expect(shownTheme(null, 'light', true)).toBe('light');
    });

    it('follows the device when the stored theme is unknown', () => {
        expect(shownTheme(null, 'sepia', true)).toBe('dark');
    });
});
