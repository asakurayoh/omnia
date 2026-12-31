// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, expect, test, vi } from 'vite-plus/test';
import Code from '../pages/SignIn/Code';

const page = vi.hoisted(() => ({
    props: { locale: 'en', addresses: { signIn: '/login', signInCode: '/login/code' } },
}));

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<object>()),
    Form: (await import('./form')).formWithAnswers({ '/login/code': { code: 'Wrong code.' } }),
    Link: (props: object) => <a {...props} />,
    usePage: () => page,
}));

afterEach(cleanup);

test('a new code is announced and clears the error of the previous one', async () => {
    render(<Code email="ann@example.com" remember={false} />);
    expect(screen.getByRole('status').textContent).toBe('If this address has access, a code was sent.');

    await userEvent.type(screen.getByLabelText('Code'), '000000{Enter}');
    expect(screen.getByText('Wrong code.')).toBeTruthy();

    await userEvent.click(screen.getByRole('button', { name: 'Send a new code' }));

    expect(screen.queryByText('Wrong code.')).toBeNull();
    expect(screen.getByLabelText<HTMLInputElement>('Code').value).toBe('');
    expect(screen.getByRole('status').textContent).toBe('If this address has access, a new code was sent.');
});
