// @vitest-environment jsdom
import { cleanup, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, beforeEach, expect, test, vi } from 'vite-plus/test';
import Home from '../pages/Home';

const page = vi.hoisted(() => ({
    props: { locale: 'fr', user: { name: 'Ann Roy' }, addresses: { profile: '/profil', signOut: '/deconnexion' } },
}));

// Outside an Inertia application, a link has no router to visit with.
vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<object>()),
    Link: ({ as: As = 'a', method, href, ...props }: { as?: 'a' | 'button'; method?: string; href: string }) => (
        <As data-method={method} data-href={href} {...props} />
    ),
    usePage: () => page,
}));

beforeEach(() => {
    vi.stubGlobal('matchMedia', () => ({ addEventListener: vi.fn(), removeEventListener: vi.fn() }));
    render(Home.layout(<Home />));
});

afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

test('the home page greets the person', () => {
    expect(screen.getByRole('heading', { name: 'Bonjour Ann Roy' })).toBeTruthy();
});

test.each([
    ['Ann Roy', 'menu', 'menuitem'],
    ['Compte', 'dialog', 'button'],
])('%s has a button to sign out', async (name, container, role) => {
    await userEvent.click(screen.getByRole('button', { name }));

    const signOut = within(screen.getByRole(container)).getByRole(role, { name: 'Se déconnecter' });
    expect([signOut.dataset.method, signOut.dataset.href]).toEqual(['post', '/deconnexion']);
});
