// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, test, vi } from 'vite-plus/test';
import Setup from '../pages/Setup';

const page = vi.hoisted(() => ({ props: { locale: 'fr' } }));

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<object>()),
    Form: (await import('./form')).formWithErrors({
        token: 'Ce jeton ne fonctionne pas.',
        language: 'Choisis une langue.',
    }),
    usePage: () => page,
}));

afterEach(cleanup);

test('the setup asks for the token, the language and the first account', () => {
    render(<Setup />);

    expect(screen.getByLabelText("Jeton d'installation").getAttribute('name')).toBe('token');
    expect(screen.getByLabelText('Ton nom').getAttribute('name')).toBe('name');
    expect(screen.getByLabelText('Ton courriel').getAttribute('type')).toBe('email');
    expect(screen.getByRole('button', { name: "Terminer l'installation" }).getAttribute('type')).toBe('submit');
});

test('the language of the browser is selected', () => {
    render(<Setup />);

    expect(screen.getByRole<HTMLInputElement>('radio', { name: 'Français' }).checked).toBe(true);
    expect(screen.getByRole<HTMLInputElement>('radio', { name: 'English' }).checked).toBe(false);
});

test('an error shows on its field', () => {
    render(<Setup />);

    const token = screen.getByLabelText("Jeton d'installation");
    expect(token.getAttribute('aria-invalid')).toBe('true');
    expect(screen.getByText('Ce jeton ne fonctionne pas.')).toBeTruthy();
});

test('the error of the language belongs to its buttons', () => {
    render(<Setup />);

    const languages = screen.getByRole('radiogroup', { name: 'Langue du site principal' });
    expect(languages.getAttribute('aria-invalid')).toBe('true');
    const error = document.getElementById(languages.getAttribute('aria-describedby')!);
    expect(error?.textContent).toBe('Choisis une langue.');
});
