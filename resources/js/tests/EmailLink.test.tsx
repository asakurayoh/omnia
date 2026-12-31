// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, expect, test, vi } from 'vite-plus/test';
import EmailLink from '../pages/Profile/EmailLink';
import EmailLinkResult from '../pages/Profile/EmailLinkResult';

const page = vi.hoisted(() => ({
    props: {
        locale: 'en',
        addresses: { confirmEmail: '/profile/email/confirm', undoEmail: '/profile/email/undo' },
    },
}));

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<object>()),
    Form: (await import('./form')).formWithErrors({}),
    Head: () => null,
    Link: (props: object) => <a {...props} />,
    usePage: () => page,
}));

afterEach(cleanup);

test.each([
    ['confirm', 'Confirm my address', '/profile/email/confirm'],
    ['undo', 'Undo the change', '/profile/email/undo'],
] as const)('the link to %s asks before it does anything', (kind, name, address) => {
    render(<EmailLink kind={kind} title="Title" email="ann@example.com" token="abc" />);

    const { form } = screen.getByRole<HTMLButtonElement>('button', { name });
    expect([form?.getAttribute('action'), form?.method]).toEqual([address, 'post']);
    expect(new FormData(form!).get('token')).toBe('abc');
    expect(screen.getByText(/ann@example\.com/)).toBeTruthy();
});

test.each([
    ['confirm', true, 'Your address was changed'],
    ['undo', true, 'Your old address is back'],
    ['undo', false, "This link doesn't work"],
] as const)('the result of %s (%s) is told', (kind, done, result) => {
    render(<EmailLinkResult kind={kind} done={done} />);

    expect(screen.getByRole('heading', { name: result })).toBeTruthy();
});
