// @vitest-environment jsdom
import { cleanup, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, expect, test, vi } from 'vite-plus/test';
import Show from '../pages/Profile/Show';

const page = vi.hoisted(() => ({
    props: {
        locale: 'fr',
        addresses: { profile: '/profil', profileEmail: '/profil/courriel', otherSessions: '/profil/sessions' },
    },
}));

const answers = vi.hoisted((): Record<string, Record<string, string>> => ({}));

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<object>()),
    Form: (await import('./form')).formWithAnswers(answers),
    usePage: () => page,
}));

afterEach(() => {
    cleanup();
    delete answers['/profil/courriel'];
});

const profile = { name: 'Ann Roy', email: 'ann@example.com' };
const devices = [
    { name: 'Firefox · Linux', last_activity: '2026-12-30T15:00:00Z', current: true },
    { name: null, last_activity: '2026-12-30T14:00:00Z', current: false },
];

test('the profile shows the name, the email and the devices', () => {
    render(<Show profile={profile} pending_email={null} devices={devices} />);

    const name = screen.getByLabelText<HTMLInputElement>('Ton nom');
    expect([name.value, name.form?.getAttribute('action')]).toEqual(['Ann Roy', '/profil']);
    expect(screen.getByText('Adresse actuelle : ann@example.com')).toBeTruthy();
    const [first, second] = screen.getAllByRole('listitem');
    expect(within(first).getByText('Cet appareil')).toBeTruthy();
    expect(within(second).getByText('Appareil inconnu')).toBeTruthy();
    expect(within(second).getByText(/^Dernière activité : 30 déc. 2026/)).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Annuler le changement' })).toBeNull();
});

test('a refused address says why', async () => {
    answers['/profil/courriel'] = { email: "C'est déjà ton adresse." };
    render(<Show profile={profile} pending_email={null} devices={devices} />);

    await userEvent.click(screen.getByRole('button', { name: 'Changer mon adresse' }));

    expect(screen.getByLabelText('Nouvelle adresse').getAttribute('aria-invalid')).toBe('true');
    expect(screen.getByText("C'est déjà ton adresse.")).toBeTruthy();
});

test('a change that waits can be cancelled', () => {
    render(<Show profile={profile} pending_email="ann.roy@example.com" devices={devices} />);

    expect(screen.getByRole('status').textContent).toContain('ann.roy@example.com');
    const cancel = screen.getByRole<HTMLButtonElement>('button', { name: 'Annuler le changement' });
    expect(cancel.form?.getAttribute('action')).toBe('/profil/courriel');
});

test.each(['Changer mon adresse', 'Annuler le changement'])('the focus stays in the section after %s', async (name) => {
    render(<Show profile={profile} pending_email="ann.roy@example.com" devices={devices} />);

    await userEvent.click(screen.getByRole('button', { name }));

    expect(document.activeElement).toBe(screen.getByRole('heading', { name: 'Courriel' }));
});

test('the area that announces the change is there before it', () => {
    render(<Show profile={profile} pending_email={null} devices={devices} />);

    const status = screen.getByRole('status');
    expect([status.textContent, status.className]).toEqual(['', '']);
});
