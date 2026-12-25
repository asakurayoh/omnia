import { afterEach, describe, expect, it, vi } from 'vite-plus/test';

import { chooseDisplay, chosenDisplay, onDisplayChange } from '@/lib/list-preferences';

describe('chooseDisplay', () => {
    afterEach(() => vi.unstubAllGlobals());

    it('shows a list another way at once, for its user alone, and saves it', async () => {
        const send = vi.fn((_path: string, _request: RequestInit) => Promise.resolve({ ok: true }));
        vi.stubGlobal('fetch', send);
        vi.stubGlobal('document', { cookie: '' });
        const changed = vi.fn();
        const stop = onDisplayChange(changed);

        chooseDisplay(1, 'books', 'grid');
        chooseDisplay(1, null, 'list');
        stop();

        expect(changed).toHaveBeenCalledTimes(2);
        expect(chosenDisplay(1, 'books')).toBe('grid');
        expect(chosenDisplay(1, null)).toBe('list');
        expect(chosenDisplay(1, 'films')).toBeUndefined();
        expect(chosenDisplay(2, 'books')).toBeUndefined();
        await vi.waitFor(() => expect(send).toHaveBeenCalledTimes(2));
        expect(send.mock.calls.map(([path, { body }]) => [path, JSON.parse(body as string)])).toEqual([
            ['/list-display', { item_type_id: 'books', display: 'grid' }],
            ['/list-display', { display: 'list' }],
        ]);
    });
});
