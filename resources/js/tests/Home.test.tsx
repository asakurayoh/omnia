// @vitest-environment jsdom
import { cleanup, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, beforeEach, expect, test, vi } from 'vite-plus/test';
import Home from '../pages/Home';

const page = vi.hoisted(() => ({
    url: '/',
    props: {
        locale: 'fr',
        user: { name: 'Ann Roy', superadmin: false },
        hasSeveralSpaces: true,
        addresses: { profile: '/profil', signOut: '/deconnexion', adminSpaces: '/admin/espaces' },
    },
}));

// Outside an Inertia application, a link has no router to visit with.
vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<object>()),
    Link: ({ as: As = 'a', method, href, ...props }: { as?: 'a' | 'button'; method?: string; href: string }) => (
        <As data-method={method} data-href={href} href={As === 'a' ? href : undefined} {...props} />
    ),
    usePage: () => page,
}));

beforeEach(() => {
    vi.stubGlobal('matchMedia', () => ({ addEventListener: vi.fn(), removeEventListener: vi.fn() }));
});

afterEach(() => {
    cleanup();
    page.props.user.superadmin = false;
    page.props.hasSeveralSpaces = true;
    vi.unstubAllGlobals();
});

const spaces = [
    { name: 'Club', path: '/club', state: 'closed' as const },
    { name: 'Famille', path: '/famille', state: 'open' as const },
];
const show = (listed = spaces) => render(Home.layout(<Home spaces={listed} />));

test('an open space is a link, and a closed one only says so', () => {
    show();

    expect(screen.getByRole('heading', { name: 'Choisis un espace' })).toBeTruthy();
    expect(screen.getByRole('link', { name: /Famille/ }).getAttribute('href')).toBe('/famille');
    expect(screen.queryByRole('link', { name: /Club/ })).toBeNull();
    expect(screen.getByText('Club').closest('li')?.textContent).toContain('Fermé');
    expect(screen.queryByRole('link', { name: "Aller à l'administration" })).toBeNull();
});

test('when every space is closed, nothing asks to choose', () => {
    show([spaces[0]]);

    expect(screen.getByRole('heading', { name: "Aucun espace ouvert pour l'instant" })).toBeTruthy();
    expect(screen.getByText('Club')).toBeTruthy();
});

test('someone without a space reads what to do', () => {
    show([]);

    expect(screen.getByText(/demande une invitation à son responsable/)).toBeTruthy();
});

test.each([[spaces], [[]]])('a superadmin has a link to the administration', (listed) => {
    page.props.user.superadmin = true;
    show(listed);

    expect(screen.getByRole('link', { name: "Aller à l'administration" }).getAttribute('href')).toBe('/admin/espaces');
});

test('the account menu leads to the other spaces, when there are some', async () => {
    show();
    await userEvent.click(screen.getByRole('button', { name: 'Ann Roy' }));
    expect(screen.getByRole('menuitem', { name: "Changer d'espace" }).getAttribute('href')).toBe('/');

    cleanup();
    page.props.hasSeveralSpaces = false;
    show();
    await userEvent.click(screen.getByRole('button', { name: 'Ann Roy' }));
    expect(screen.queryByRole('menuitem', { name: "Changer d'espace" })).toBeNull();
});

test.each([
    ['Ann Roy', 'menu', 'menuitem'],
    ['Compte', 'dialog', 'button'],
])('%s has a button to sign out', async (name, container, role) => {
    show();
    await userEvent.click(screen.getByRole('button', { name }));

    const signOut = within(screen.getByRole(container)).getByRole(role, { name: 'Se déconnecter' });
    expect([signOut.dataset.method, signOut.dataset.href]).toEqual(['post', '/deconnexion']);
});
