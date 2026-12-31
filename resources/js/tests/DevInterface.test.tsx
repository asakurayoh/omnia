// @vitest-environment jsdom
import { cleanup, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import type { ComponentProps } from 'react';
import { afterEach, beforeEach, expect, test, vi } from 'vite-plus/test';
import DevInterface from '../pages/Dev/Interface';

const page = vi.hoisted(() => ({ props: {} }));

// Outside an Inertia application, there is no router and no document head.
vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<object>()),
    Head: () => null,
    Link: (props: ComponentProps<'a'>) => <a {...props} />,
    usePage: () => page,
}));

beforeEach(() => {
    vi.stubGlobal('matchMedia', () => ({ matches: false, addEventListener: vi.fn(), removeEventListener: vi.fn() }));
});

afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

function show(locale: 'en' | 'fr') {
    page.props = { locale };
    render(DevInterface.layout(<DevInterface locale={locale} page="components" />));
}

test.each([
    ['en', ['Buttons', 'Fields', 'Dialog', 'Menu', 'Table', 'Badges', 'Messages']],
    ['fr', ['Boutons', 'Champs', 'Boîte de dialogue', 'Menu', 'Tableau', 'Étiquettes', 'Messages']],
] as const)('the page shows every component (%s)', (locale, titles) => {
    show(locale);

    expect(screen.getAllByRole('heading', { level: 2 }).map((title) => title.textContent)).toEqual(
        expect.arrayContaining([...titles]),
    );
});

test('a field announces its help and its error', () => {
    show('en');
    const email = screen.getByRole('textbox', { name: 'Email' });
    const described = (email.getAttribute('aria-describedby') ?? '')
        .split(' ')
        .map((id) => document.getElementById(id)?.textContent);

    expect(email.getAttribute('aria-invalid')).toBe('true');
    expect(described).toEqual(['We never share it.', 'This address is not valid.']);
    expect(screen.getByRole('textbox', { name: 'Name' }).getAttribute('aria-invalid')).toBeNull();
});

test('each value of the table has the name of its column, for phones', () => {
    show('en');
    const [, row] = within(screen.getByRole('table')).getAllByRole('row');

    expect(
        within(row)
            .getAllByRole('cell')
            .map((cell) => cell.getAttribute('data-label')),
    ).toEqual(['Title', 'Author', 'Status']);
});

test('the dialog works with the keyboard and gives the focus back', async () => {
    show('en');
    const button = screen.getByRole('button', { name: 'Open the dialog' });
    button.focus();
    await userEvent.keyboard('{Enter}');

    const dialog = screen.getByRole('dialog', { name: 'Remove this book?' });
    expect(dialog.contains(document.activeElement)).toBe(true);

    await userEvent.keyboard('{Escape}');
    expect(document.activeElement).toBe(button);
});

test('a message appears after an action', async () => {
    show('en');
    await userEvent.click(screen.getByRole('button', { name: 'Show a message' }));

    expect(await screen.findByText('The book was added.')).toBeTruthy();
});
