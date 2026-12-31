// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import type { ComponentProps, ReactNode } from 'react';
import { afterEach, beforeEach, expect, test, vi } from 'vite-plus/test';
import { SpaceLayout } from '../layouts/space-layout';
import ErrorPage from '../pages/Error';
import VisitOver from '../pages/Spaces/VisitOver';

const links = { home: '/famille', members: '/famille/membres', settings: null, journal: null };
const visited = { role: 'manager', links: { ...links, leave: null }, leaveVisit: '/admin/spaces/1/visit' };
const joined = { role: 'manager', links: { ...links, leave: '/famille/quitter' }, leaveVisit: null };

const page = vi.hoisted(() => ({
    url: '/famille',
    props: {
        locale: 'fr',
        addresses: { profile: '/profile', signOut: '/logout', adminSpaces: '/admin/spaces' },
        user: { name: 'Ann', superadmin: true },
        currentSpace: undefined as unknown,
    },
}));

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<object>()),
    Head: ({ children }: { children?: ReactNode }) => children,
    Form: (await import('./form')).formWithErrors({}),
    Link: (props: ComponentProps<'a'>) => <a {...props} />,
    usePage: () => page,
}));

beforeEach(() => {
    vi.stubGlobal('matchMedia', () => ({ addEventListener: vi.fn(), removeEventListener: vi.fn() }));
    vi.stubGlobal(
        'ResizeObserver',
        class {
            observe = vi.fn();
            disconnect = vi.fn();
        },
    );
});

afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
});

const banner = () => screen.queryByText('Tu visites cet espace en tant que superadmin');

test('the banner of a visit leads out of it', () => {
    page.props.currentSpace = visited;
    render(<SpaceLayout>Bonjour</SpaceLayout>);

    expect(banner()).toBeTruthy();
    const { form } = screen.getByRole<HTMLButtonElement>('button', { name: 'Quitter la visite' });
    expect([form?.getAttribute('action'), form?.getAttribute('method')]).toEqual(['/admin/spaces/1/visit', 'delete']);
});

test('the page knows the height of the banner while it is there', () => {
    let measure: ResizeObserverCallback = () => {};
    vi.stubGlobal(
        'ResizeObserver',
        class {
            constructor(callback: ResizeObserverCallback) {
                measure = callback;
            }
            observe = vi.fn();
            disconnect = vi.fn();
        },
    );
    const height = () => document.documentElement.style.getPropertyValue('--visit-banner');
    page.props.currentSpace = visited;
    const { unmount } = render(<SpaceLayout>Bonjour</SpaceLayout>);

    measure([{ target: { offsetHeight: 57 } } as unknown as ResizeObserverEntry], {} as ResizeObserver);
    expect(height()).toBe('57px');

    unmount();
    expect(height()).toBe('');
});

test('a member has no banner, and only a member can leave the space for good', async () => {
    page.props.currentSpace = joined;
    const { rerender } = render(<SpaceLayout>Bonjour</SpaceLayout>);
    expect(banner()).toBeNull();
    await userEvent.click(screen.getByRole('button', { name: 'Compte' }));
    expect(screen.getByRole('link', { name: "Quitter l'espace" })).toBeTruthy();

    page.props.currentSpace = visited;
    rerender(<SpaceLayout>Bonjour</SpaceLayout>);
    expect(screen.getByRole('link', { name: 'Administration' })).toBeTruthy();
    expect(screen.queryByRole('link', { name: "Quitter l'espace" })).toBeNull();
});

test('an error page keeps the banner of the visit', () => {
    page.props.currentSpace = visited;
    const { rerender } = render(<ErrorPage error={{ status: 404 }} />);
    expect(banner()).toBeTruthy();

    page.props.currentSpace = undefined;
    rerender(<ErrorPage error={{ status: 404 }} />);
    expect(banner()).toBeNull();
});

test('once the hour passed, the page leads to the administration', () => {
    page.props.currentSpace = undefined;
    render(<VisitOver space="Famille" />);

    expect(screen.getByRole('heading').textContent).toBe('Ta visite est terminée');
    expect(screen.getByRole('link', { name: "Aller à l'administration" }).getAttribute('href')).toBe('/admin/spaces');
});
