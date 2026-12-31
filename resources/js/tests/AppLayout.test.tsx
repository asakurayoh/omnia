// @vitest-environment jsdom
import { act, cleanup, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { BookIcon, UserIcon } from 'lucide-react';
import type { ComponentProps } from 'react';
import { afterEach, beforeEach, expect, test, vi } from 'vite-plus/test';
import { AppLayout } from '../layouts/app-layout';
import { announcePageChanges } from '../lib/page-changes';

// Outside an Inertia application, a link has no router to visit with.
vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<object>()),
    Link: (props: ComponentProps<'a'>) => <a {...props} />,
    usePage: () => ({ props: { locale: 'en' } }),
}));

const query = { addEventListener: vi.fn(), removeEventListener: vi.fn() };

const menu = [
    {
        title: 'Home',
        links: [
            {
                label: 'Books',
                href: '#books',
                icon: BookIcon,
                count: 24,
                current: true,
                children: [{ label: 'To read', href: '#to-read', count: 6 }],
            },
        ],
    },
    { links: [{ label: 'Authors', href: '#authors', icon: UserIcon }] },
];
const account = {
    name: 'Ann Roy',
    links: [
        { label: 'My profile', href: '#profile', icon: UserIcon },
        { label: 'Help', href: '#help', icon: BookIcon },
    ],
};

beforeEach(() => {
    vi.stubGlobal('matchMedia', () => query);
    render(
        <AppLayout menu={menu} account={account}>
            <h1>Books</h1>
        </AppLayout>,
    );
});

afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
    vi.clearAllMocks();
});

function button(name: string) {
    return screen.getByRole('button', { name });
}

test('the first link skips to the content', async () => {
    await userEvent.tab();

    expect(document.activeElement?.textContent).toBe('Skip to content');
    expect(document.activeElement?.getAttribute('href')).toBe('#content');
    expect(document.querySelector('main')?.id).toBe('content');
});

test('only the link of the current page is marked', () => {
    const current = document.querySelectorAll('[aria-current="page"]');

    expect([...current].map((link) => link.getAttribute('href'))).toEqual(['#books']);
});

test.each([
    ['Menu', 'To read'],
    ['Account', 'My profile'],
])('the panel of %s works with the keyboard and gives the focus back', async (name, link) => {
    button(name).focus();
    await userEvent.keyboard('{Enter}');

    const panel = screen.getByRole('dialog');
    expect(within(panel).getByRole('link', { name: new RegExp(link) })).toBeTruthy();
    expect(panel.contains(document.activeElement)).toBe(true);

    await userEvent.keyboard('{Escape}');

    expect(screen.queryByRole('dialog')).toBeNull();
    expect(document.activeElement).toBe(button(name));
});

test.each([
    ['Menu', 'Authors'],
    ['Account', 'Help'],
])('choosing a link closes the panel of %s', async (name, link) => {
    await userEvent.click(button(name));
    await userEvent.click(within(screen.getByRole('dialog')).getByRole('link', { name: link }));

    expect(screen.queryByRole('dialog')).toBeNull();
});

function navigate(url: string) {
    const detail = { page: { url, component: 'Page', props: {} } };
    act(() => void document.dispatchEvent(new CustomEvent('inertia:navigate', { detail })));
}

test.each([
    ['Menu', 'Authors'],
    ['Account', 'Help'],
])('after a link of the panel of %s, the focus goes to the new page', async (name, link) => {
    const stop = announcePageChanges();
    navigate('/books');
    await userEvent.click(button(name));
    await userEvent.click(within(screen.getByRole('dialog')).getByRole('link', { name: link }));
    navigate('/other');

    await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('main')));
    stop();
});

test.each([
    ['Menu', 'dialog'],
    ['Account', 'dialog'],
    ['Ann Roy', 'menu'],
])('%s closes when the Back button changes the page, which takes the focus', async (name, role) => {
    const stop = announcePageChanges();
    navigate('/books');
    await userEvent.click(button(name));
    expect(screen.getByRole(role)).toBeTruthy();
    navigate('/other');

    expect(screen.queryByRole(role)).toBeNull();
    await waitFor(() => expect(document.activeElement).toBe(screen.getByRole('main')));
    stop();
});

test.each([
    ['Menu', 'dialog'],
    ['Account', 'dialog'],
    ['Ann Roy', 'menu'],
])('%s closes when the window switches between a phone and a computer', async (name, role) => {
    await userEvent.click(button(name));
    expect(screen.getByRole(role)).toBeTruthy();
    act(() => query.addEventListener.mock.calls.forEach(([, listener]) => (listener as () => void)()));

    expect(screen.queryByRole(role)).toBeNull();
});

test('the account menu works with the keyboard and gives the focus back', async () => {
    button('Ann Roy').focus();
    await userEvent.keyboard('{Enter}');
    expect(document.activeElement?.textContent).toBe('My profile');

    await userEvent.keyboard('{ArrowDown}');
    expect(document.activeElement?.textContent).toBe('Help');

    await userEvent.keyboard('{Escape}');
    expect(document.activeElement).toBe(button('Ann Roy'));
});
