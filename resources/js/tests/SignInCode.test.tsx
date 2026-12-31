// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, test, vi } from 'vite-plus/test';
import Code from '../pages/SignIn/Code';

const page = vi.hoisted(() => ({
    props: { locale: 'fr', addresses: { signIn: '/connexion', signInCode: '/connexion/code' } },
}));

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<object>()),
    Form: (await import('./form')).formWithErrors({
        code: 'Ce code ne fonctionne pas.',
        email: 'Réessaie dans 1 minute.',
    }),
    Link: (props: object) => <a {...props} />,
    usePage: () => page,
}));

afterEach(cleanup);

test('the page asks for the code, which phones can fill in', () => {
    render(<Code email="ann@example.com" remember={false} />);

    const code = screen.getByLabelText<HTMLInputElement>('Code');
    expect(code.name).toBe('code');
    expect(code.inputMode).not.toBe('numeric');
    expect(code.getAttribute('autocapitalize')).toBe('characters');
    expect(code.autocomplete).toBe('one-time-code');
    expect(code.form?.getAttribute('action')).toBe('/connexion/code');
    expect(code.getAttribute('aria-invalid')).toBe('true');
    expect(screen.getByText('Ce code ne fonctionne pas.')).toBeTruthy();
});

test('it never says whether the account exists', () => {
    render(<Code email="ann@example.com" remember={false} />);

    expect(screen.getByText('Si cette adresse a accès, un code a été envoyé.')).toBeTruthy();
    expect(screen.getByText('ann@example.com')).toBeTruthy();
});

test.each([true, false])('a new code goes to the same address, with the same choice (%s)', (remember) => {
    render(<Code email="ann@example.com" remember={remember} />);

    const { form } = screen.getByRole<HTMLButtonElement>('button', { name: 'Envoyer un nouveau code' });
    expect(form?.getAttribute('action')).toBe('/connexion');
    const sent = new FormData(form!);
    expect([sent.get('email'), sent.get('remember')]).toEqual(['ann@example.com', remember ? '1' : null]);
    expect(screen.getByText('Réessaie dans 1 minute.')).toBeTruthy();
});
