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
    ['return', 'Confirm my address', '/profile/email/confirm'],
    ['undo', 'Undo the change', '/profile/email/undo'],
] as const)('the link to %s asks before it does anything', (kind, name, address) => {
    render(<EmailLink kind={kind} title="Title" email="ann@example.com" name="Ann Roy" token="abc" />);

    const { form } = screen.getByRole<HTMLButtonElement>('button', { name });
    expect([form?.getAttribute('action'), form?.method]).toEqual([address, 'post']);
    expect(new FormData(form!).get('token')).toBe('abc');
    expect(screen.getByText('Account: Ann Roy')).toBeTruthy();
    expect(screen.getByText(/ann@example\.com/)).toBeTruthy();
});

test.each([
    ['changed', 'Your address was changed'],
    ['restored', 'Your old address is back'],
    [null, "This link doesn't work"],
] as const)('the result of the link is told (%s)', (result, title) => {
    render(<EmailLinkResult result={result} />);

    expect(screen.getByRole('heading', { name: title })).toBeTruthy();
});
