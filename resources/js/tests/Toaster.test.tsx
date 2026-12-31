// @vitest-environment jsdom
import { act, cleanup, render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { toast } from 'sonner';
import { afterEach, beforeEach, describe, expect, test, vi } from 'vite-plus/test';
import { Toaster } from '../components/ui/toaster';

// Outside an Inertia application, there is no page.
vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<object>()),
    usePage: () => ({ props: { locale: 'en' } }),
}));

const button = (name: string) => screen.getByRole('button', { name });
const field = () => screen.getByRole('textbox', { name: 'Name' });
const message = (text: string) => screen.getByText(text).closest<HTMLElement>('[data-sonner-toast]');

async function show(...texts: string[]) {
    texts.forEach((text) => toast(text, { id: text }));
    await screen.findByText(texts[texts.length - 1]);
}

async function end(text: string) {
    toast.dismiss(text);
    await waitFor(() => expect(screen.queryByText(text)).toBeNull());
}

describe.each([
    ['a computer', true],
    ['a phone', false],
])('on %s', (_, matches) => {
    beforeEach(() => {
        vi.stubGlobal('matchMedia', () => ({ matches, addEventListener: vi.fn(), removeEventListener: vi.fn() }));
        render(
            <>
                <main tabIndex={-1}>
                    <button>Before</button>
                    <input aria-label="Name" />
                </main>
                <Toaster />
                <button>After</button>
            </>,
        );
    });

    afterEach(() => {
        // Messages outlive the page that shows them.
        toast.dismiss();
        cleanup();
        vi.unstubAllGlobals();
    });

    test.each([[['One']], [['One', 'Two', 'Three']]])(
        'the Tab key goes past the messages %j, both ways',
        async (texts) => {
            await show(...texts);
            // The latest comes first.
            const messages = texts.map(message).reverse();
            field().focus();

            for (const next of [...messages, button('After')]) {
                await userEvent.tab();
                expect(document.activeElement).toBe(next);
            }
            for (const next of [...messages.reverse(), field(), button('Before')]) {
                await userEvent.tab({ shift: true });
                expect(document.activeElement).toBe(next);
            }
        },
    );

    test('a click outside a message that has the focus keeps the focus where it lands', async () => {
        await show('One');
        button('Before').focus();
        act(() => message('One')?.focus());

        await userEvent.click(field());

        expect(document.activeElement).toBe(field());
    });

    test('a message that goes away leaves the focus elsewhere in the page alone', async () => {
        await show('One');
        button('Before').focus();
        act(() => message('One')?.focus());
        field().focus();

        await end('One');

        expect(document.activeElement).toBe(field());
    });

    test('a message that goes away with the focus gives it back, once', async () => {
        await show('One', 'Two');
        button('Before').focus();
        act(() => message('One')?.focus());

        await end('One');
        expect(document.activeElement).toBe(button('Before'));

        field().focus();
        await end('Two');
        await show('Three');
        expect(document.activeElement).toBe(field());
    });

    test('a message keeps the focus while the window is in the background', async () => {
        await show('One');
        button('Before').focus();
        act(() => message('One')?.focus());
        // The browser says that the focus leaves, but the message stays the active element.
        act(() => void message('One')?.dispatchEvent(new FocusEvent('focusout', { bubbles: true })));

        await end('One');

        expect(document.activeElement).toBe(button('Before'));
    });

    test('a message that goes away leaves alone a focus that moved while the window was in the background', async () => {
        await show('One');
        button('Before').focus();
        act(() => message('One')?.focus());
        // Chromium sends no event when a script moves the focus in a window in the background.
        const silence = (event: Event) => event.stopImmediatePropagation();
        window.addEventListener('focusout', silence, true);
        field().focus();
        window.removeEventListener('focusout', silence, true);

        await end('One');

        expect(document.activeElement).toBe(field());
    });

    test('the content gets the focus of a message that goes away when what had it before is gone', async () => {
        await show('One');
        act(() => message('One')?.focus());

        await end('One');

        expect(document.activeElement).toBe(screen.getByRole('main'));
    });

    test('the shortcut goes to the messages, whose buttons work with the keyboard', async () => {
        const undo = vi.fn();
        toast('One', { action: { label: 'Undo', onClick: undo } });
        await screen.findByText('One');
        field().focus();

        await userEvent.keyboard('{Alt>}t{/Alt}');
        expect(screen.getByRole('list')).toBe(document.activeElement);
        await userEvent.tab();
        await userEvent.tab();
        expect(document.activeElement).toBe(button('Undo'));
        await userEvent.keyboard('{Enter}');

        expect(undo).toHaveBeenCalledOnce();
        await waitFor(() => expect(document.activeElement).toBe(field()));
    });

    test('screen readers announce the messages', async () => {
        await show('One');

        expect(message('One')?.closest('[aria-live="polite"]')).toBe(screen.getByRole('region', { name: /^Messages/ }));
    });
});
