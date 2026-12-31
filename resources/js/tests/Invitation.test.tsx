// @vitest-environment jsdom
import { cleanup, render, screen } from '@testing-library/react';
import type { ComponentProps } from 'react';
import { afterEach, expect, test, vi } from 'vite-plus/test';
import Invitation, { type State } from '../pages/Invitation';

const page = vi.hoisted(() => ({
    props: { locale: 'en', siteName: 'Chez Ann', user: null as { name: string } | null },
}));

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<object>()),
    Head: ({ title }: { title: string }) => <title>{title}</title>,
    Form: (await import('./form')).formWithErrors({}),
    Link: (props: ComponentProps<'a'>) => <a {...props} />,
    usePage: () => page,
}));

afterEach(() => {
    cleanup();
    page.props.user = null;
});

const invitation = {
    id: '01K',
    email: 'lou@example.com',
    role: 'member' as const,
    space: 'Famille',
    inviter: 'Sam',
};

function show(state: State) {
    render(
        <Invitation
            state={state}
            title="Join “Famille”"
            invitation={state === 'invalid' ? null : invitation}
            links={{ accept: '/invitation', session: '/invitation/session' }}
        />,
    );
}

/** The address and the method of the form of a button, with the invitation that it sends. */
function formOf(name: string) {
    const form = screen.getByRole<HTMLButtonElement>('button', { name }).form;

    return [form?.getAttribute('action'), form?.getAttribute('method'), new FormData(form!).get('invitation')];
}

test('a new person sees who invites them, and gives their name', () => {
    show('new');

    expect(document.title).toBe('Join “Famille” · Chez Ann');
    expect(screen.getByText('Sam invites you as a member.')).toBeTruthy();
    expect(screen.getByText('You will sign in with lou@example.com.')).toBeTruthy();
    expect(screen.getByLabelText<HTMLInputElement>('Your name').name).toBe('name');
    expect(formOf('Accept the invitation')).toEqual(['/invitation', 'post', '01K']);
});

test('someone with an account asks for a code first', () => {
    show('sign_in');

    expect(screen.queryByRole('button', { name: 'Accept the invitation' })).toBeNull();
    expect(formOf('Get a code')).toEqual(['/invitation/session', 'post', '01K']);
});

test('the right account only accepts', () => {
    show('ready');

    expect(screen.queryByLabelText('Your name')).toBeNull();
    expect(formOf('Accept the invitation')).toEqual(['/invitation', 'post', '01K']);
});

test('another account is offered to sign out', () => {
    page.props.user = { name: 'Kim' };
    show('other_account');

    expect(screen.getByText(/You are signed in as Kim.*lou@example.com/)).toBeTruthy();
    expect(formOf('Sign out').slice(0, 2)).toEqual(['/invitation/session', 'delete']);
});

test.each(['other_account', 'closed', 'reserved', 'invalid'] as const)('when it is %s, one can go home', (state) => {
    show(state);

    expect(screen.getByRole('link', { name: 'Go to the home page' }).getAttribute('href')).toBe('/');
});

test.each([
    ['closed', /space is closed for now/],
    ['reserved', /can still take it back/],
    ['invalid', /may have expired/],
] as const)('when the invitation is %s, the page says so and has no form', (state, text) => {
    show(state);

    expect(screen.getByText(text)).toBeTruthy();
    expect(screen.queryByRole('button')).toBeNull();
});
