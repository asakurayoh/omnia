// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, test, vi } from 'vite-plus/test';
import Email from '../pages/SignIn/Email';

const page = vi.hoisted(() => ({ props: { locale: 'fr', addresses: { signIn: '/connexion' } } }));

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<object>()),
    Form: (await import('./form')).formWithErrors({ email: 'Réessaie dans 1 minute.' }),
    usePage: () => page,
}));

afterEach(cleanup);

test('the sign-in page asks for an email, and whether to stay signed in', () => {
    render(<Email />);

    const email = screen.getByLabelText<HTMLInputElement>('Courriel');
    expect(email.name).toBe('email');
    expect(email.form?.getAttribute('action')).toBe('/connexion');
    expect(screen.getByRole<HTMLInputElement>('checkbox', { name: 'Rester connecté' }).checked).toBe(false);
    expect(screen.getByRole('button', { name: 'Recevoir un code' })).toBeTruthy();
});

test('it says how long to wait', () => {
    render(<Email />);

    expect(screen.getByLabelText('Courriel').getAttribute('aria-invalid')).toBe('true');
    expect(screen.getByText('Réessaie dans 1 minute.')).toBeTruthy();
});
