// @vitest-environment jsdom
import { act, cleanup, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterAll, beforeAll, expect, test, vi } from 'vite-plus/test';
import { Dialog, DialogContent } from '../components/ui/dialog';

const status = {
    user: null,
    space: null,
    role: null,
    waitsForCode: false,
    installed: true,
    database: 'db',
    users: [],
    spaces: [],
};

beforeAll(async () => {
    vi.stubGlobal('fetch', () => Promise.resolve(new Response(JSON.stringify(status))));
    // The real entry point, with the element that `app.html` gives it.
    document.body.innerHTML = '<div id="developer-toolbar"></div>';
    await act(async () => {
        await import('../dev/toolbar');
    });
});

afterAll(() => {
    cleanup();
    vi.unstubAllGlobals();
});

const dialog = () => screen.queryByRole('dialog', { name: 'Page' });
const panel = () => screen.queryByRole('region', { name: 'Developer toolbar' });

test('above an open dialog, the toolbar works with the keyboard and leaves the dialog open', async () => {
    render(
        <Dialog defaultOpen>
            <DialogContent title="Page">
                <button type="button">Save</button>
            </DialogContent>
        </Dialog>,
    );
    expect(document.activeElement?.textContent).toBe('Save');

    await userEvent.keyboard('{Alt>}{Shift>}{d}{/Shift}{/Alt}');
    expect(document.activeElement?.getAttribute('aria-label')).toBe('Developer toolbar');
    await userEvent.keyboard('{Enter}');
    expect(document.activeElement).toBe(panel());

    await userEvent.click(await screen.findByRole('button', { name: 'Reset' }));
    expect(document.activeElement?.textContent).toBe('Cancel');
    await userEvent.keyboard('{Enter}');
    expect(document.activeElement).toBe(panel());

    await userEvent.keyboard('{Escape}');
    expect(panel()).toBeNull();
    expect(dialog()).toBeTruthy();

    // Back in the dialog, Escape is for the dialog again.
    screen.getByText('Save').focus();
    await userEvent.keyboard('{Escape}');
    expect(dialog()).toBeNull();
});
