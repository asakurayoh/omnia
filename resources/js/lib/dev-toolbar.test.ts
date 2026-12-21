import { describe, expect, it } from 'vite-plus/test';

import { devToolbarShortcut, devToolbarVisible, isDevToolbarShortcut, withDevToolbarChoice } from '@/lib/dev-toolbar';

describe('devToolbarVisible', () => {
    it('follows the choice, automated or not', () => {
        expect(devToolbarVisible('shown', false)).toBe(true);
        expect(devToolbarVisible('shown', true)).toBe(true);
        expect(devToolbarVisible('hidden', false)).toBe(false);
        expect(devToolbarVisible('hidden', true)).toBe(false);
    });

    it('shows the button without a choice, unless automation drives the browser', () => {
        expect(devToolbarVisible(null, false)).toBe(true);
        expect(devToolbarVisible(null, true)).toBe(false);
    });
});

describe('withDevToolbarChoice', () => {
    it('adds the parameter after the others, on the same path', () => {
        expect(withDevToolbarChoice('/activity-log?log=security&page=2', 'hide')).toBe(
            '/activity-log?log=security&page=2&dev_toolbar=hide',
        );
        expect(withDevToolbarChoice('/', 'show')).toBe('/?dev_toolbar=show');
    });

    it('replaces an earlier choice', () => {
        expect(withDevToolbarChoice('/item-types?dev_toolbar=hide', 'show')).toBe('/item-types?dev_toolbar=show');
    });

    it('takes a full address and keeps only its path', () => {
        expect(withDevToolbarChoice('https://omnia.test/help/items?q=1#top', 'hide')).toBe(
            '/help/items?q=1&dev_toolbar=hide#top',
        );
    });
});

describe('devToolbarShortcut', () => {
    it('uses the Apple symbols on a Mac', () => {
        expect(devToolbarShortcut('Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7)')).toBe('⌥⇧D');
        expect(devToolbarShortcut('Mozilla/5.0 (X11; Linux x86_64)')).toBe('Alt+Shift+D');
        expect(devToolbarShortcut('Mozilla/5.0 (Windows NT 10.0; Win64; x64)')).toBe('Alt+Shift+D');
    });
});

describe('isDevToolbarShortcut', () => {
    const press = { altKey: true, shiftKey: true, ctrlKey: false, metaKey: false, code: 'KeyD' };

    it('matches Alt+Shift and the D key, whatever it types', () => {
        expect(isDevToolbarShortcut(press)).toBe(true);
    });

    it('ignores other keys and modifiers', () => {
        expect(isDevToolbarShortcut({ ...press, code: 'KeyE' })).toBe(false);
        expect(isDevToolbarShortcut({ ...press, shiftKey: false })).toBe(false);
        expect(isDevToolbarShortcut({ ...press, ctrlKey: true })).toBe(false);
        expect(isDevToolbarShortcut({ ...press, metaKey: true })).toBe(false);
    });
});
