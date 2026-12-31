// @vitest-environment jsdom
import { cleanup, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import type { ComponentProps } from 'react';
import { afterEach, beforeEach, expect, test, vi } from 'vite-plus/test';
import Journal from '../pages/Spaces/Journal';
import Language from '../pages/Spaces/Language';
import Settings from '../pages/Spaces/Settings';

const page = vi.hoisted(() => ({ flash: { toast: 'Tu as quitté « Club ».' }, props: { locale: 'fr' } }));

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<object>()),
    Form: (await import('./form')).formWithErrors({}),
    Link: ({
        onSuccess,
        preserveState,
        ...props
    }: ComponentProps<'a'> & { onSuccess: () => void; preserveState: boolean }) => (
        <a
            data-preserve={preserveState}
            onClick={(event) => {
                event.preventDefault();
                onSuccess();
            }}
            {...props}
        />
    ),
    usePage: () => page,
}));

beforeEach(() => {
    vi.stubGlobal('matchMedia', () => ({ addEventListener: vi.fn(), removeEventListener: vi.fn() }));
});

afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

const entry = {
    id: '1',
    who: 'Sam',
    what: 'Invitation envoyée',
    details: [{ label: 'Courriel', value: 'lou@example.com' }],
    duringVisit: false,
    at: '2026-12-31T17:00:00Z',
};
const pages = { path: '/famille/journal', current: 2, last: 3 };

test('an entry tells who did what and when', () => {
    render(<Journal entries={[entry, { ...entry, id: '2', who: null, details: [] }]} pages={{ ...pages, last: 1 }} />);

    const [, first, second] = screen.getAllByRole('row');
    const cells = within(first).getAllByRole('cell');
    expect(cells.map((cell) => cell.textContent)).toEqual([
        'Invitation envoyéeCourriel : lou@example.com',
        'Sam',
        expect.stringMatching(/31 déc/),
    ]);
    expect(within(second).getByText('—')).toBeTruthy();
    expect(screen.queryByRole('navigation')).toBeNull();
});

test('an entry made during a visit is marked', () => {
    render(<Journal entries={[{ ...entry, duringVisit: true }, entry]} pages={{ ...pages, last: 1 }} />);

    const [, first, second] = screen.getAllByRole('row');
    expect(within(first).getByText('Pendant une visite')).toBeTruthy();
    expect(within(second).queryByText('Pendant une visite')).toBeNull();
});

test('the pager leads to the newer and older entries, then gives the focus to the content', async () => {
    const { rerender } = render(
        <main tabIndex={-1}>
            <Journal entries={[entry]} pages={pages} />
        </main>,
    );
    const links = () => screen.getAllByRole('link').map((link) => [link.textContent, link.getAttribute('href')]);
    expect(links()).toEqual([
        ['Plus récent', '/famille/journal?page=1'],
        ['Plus ancien', '/famille/journal?page=3'],
    ]);
    expect(screen.getByRole('status').textContent).toBe('Page 2 de 3');

    await userEvent.click(screen.getByRole('link', { name: 'Plus ancien' }));
    expect(document.activeElement).toBe(screen.getByRole('main'));

    rerender(<Journal entries={[entry]} pages={{ ...pages, current: 3 }} />);
    expect(links()).toEqual([['Plus récent', '/famille/journal?page=2']]);
});

test('the choice of the language starts with the one of the superadmin', async () => {
    render(<Language language="en" action="/club/language" />);

    expect(screen.getByRole<HTMLInputElement>('radio', { name: 'English' }).checked).toBe(true);
    const { form } = screen.getByRole<HTMLButtonElement>('button', { name: 'Continuer' });
    expect([form?.getAttribute('action'), form?.getAttribute('method')]).toEqual(['/club/language', 'put']);
    expect(await screen.findByText('Tu as quitté « Club ».')).toBeTruthy();
});

test('the settings show the address without a field to change it', () => {
    render(<Settings name="Famille" address="/famille" language="fr" action="/famille/reglages" />);

    expect(screen.getAllByRole<HTMLInputElement>('textbox').map((field) => field.value)).toEqual(['Famille']);
    expect(screen.getByText('/famille')).toBeTruthy();
    expect(screen.getByText('Seul un superadmin peut la changer.')).toBeTruthy();
});
