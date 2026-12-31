// @vitest-environment jsdom
import { cleanup, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import type { ComponentProps } from 'react';
import { afterEach, beforeEach, expect, test, vi } from 'vite-plus/test';
import { SpaceLayout } from '../layouts/space-layout';
import Agreement, { type State } from '../pages/Spaces/Agreement';
import Leave from '../pages/Spaces/Leave';
import Members from '../pages/Spaces/Members';

const page = vi.hoisted(() => ({
    url: '/family/members',
    flash: {},
    props: {
        locale: 'en',
        addresses: { profile: '/profile', signOut: '/logout', adminSpaces: '/admin/spaces' },
        user: { name: 'Sam', superadmin: false },
        currentSpace: {
            role: 'manager',
            links: {
                home: '/family',
                itemTypes: '/family/item-types' as string | null,
                sharedFields: '/family/shared-fields' as string | null,
                members: '/family/members' as string | null,
                settings: '/family/settings' as string | null,
                journal: '/family/journal' as string | null,
                leave: '/family/leave',
            },
        },
    },
}));

const managerLinks = {
    itemTypes: '/family/item-types',
    sharedFields: '/family/shared-fields',
    members: '/family/members',
    settings: '/family/settings',
    journal: '/family/journal',
};

const answers = vi.hoisted((): Record<string, Record<string, string>> => ({}));

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<object>()),
    Form: (await import('./form')).formWithAnswers(answers),
    Link: (props: ComponentProps<'a'>) => <a {...props} />,
    usePage: () => page,
}));

beforeEach(() => {
    vi.stubGlobal('matchMedia', () => ({ addEventListener: vi.fn(), removeEventListener: vi.fn() }));
});

afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
    delete answers['/family/members/invitations'];
    Object.assign(page.props.currentSpace.links, managerLinks);
});

const member = (id: number, name: string, role: 'manager' | 'member' | 'reader', isYou = false) => ({
    id,
    name,
    email: `${name.toLowerCase()}@example.com`,
    role,
    isYou,
    link: `/family/members/${id}`,
    ask: role === 'manager' && !isYou ? `/family/members/${id}/request` : null,
});

const invitation = (email: string, expired: boolean) => ({
    id: email,
    email,
    role: 'reader' as const,
    expiresAt: '2027-01-07T17:00:00Z',
    expired,
    link: `/family/members/invitations/${email}`,
});

const request = {
    id: '7',
    name: 'Kim',
    asker: 'Sam',
    change: 'reader' as const,
    expiresAt: '2027-01-07T17:00:00Z',
    waitsForSuperadmin: false,
    cancel: '/family/members/1/request' as string | null,
    answer: null,
};

function show(requests: ComponentProps<typeof Members>['requests'] = []) {
    render(
        <Members
            members={[member(1, 'Kim', 'manager'), member(2, 'Lou', 'member'), member(3, 'Sam', 'manager', true)]}
            requests={requests}
            invitations={[invitation('alex@example.com', false), invitation('max@example.com', true)]}
            links={{ invite: '/family/members/invitations' }}
        />,
    );
}

const row = (text: string) => screen.getByText(text).closest('tr')!;

test('members and readers can be changed or removed, and another manager only asked', () => {
    show();

    expect(
        within(row('Lou'))
            .getAllByRole('button')
            .map((button) => button.getAttribute('aria-label')),
    ).toEqual(['Change the role of Lou', 'Remove Lou']);
    expect(within(row('Kim')).getAllByRole('button')).toHaveLength(1);
    expect(within(row('Kim')).getByRole('button', { name: 'Ask Kim to change' })).toBeTruthy();
    expect(within(row('Sam (you)')).queryByRole('button')).toBeNull();
});

test('an invitation shows when it expires, or that it did', () => {
    show();

    expect(within(row('alex@example.com')).getByText(/Jan.* 7/)).toBeTruthy();
    expect(within(row('max@example.com')).getByText('Expired')).toBeTruthy();
    const again = within(row('max@example.com')).getByRole<HTMLButtonElement>('button', { name: /^Send again/ });
    expect([again.form?.getAttribute('action'), again.form?.getAttribute('method')]).toEqual([
        '/family/members/invitations/max@example.com',
        'put',
    ]);
});

test('making someone a manager warns that one manager can not undo it', async () => {
    show();
    await userEvent.click(screen.getByRole('button', { name: 'Change the role of Lou' }));
    const dialog = within(screen.getByRole('dialog'));

    expect(dialog.getByRole<HTMLInputElement>('radio', { name: /^Member/ }).checked).toBe(true);
    expect(dialog.queryByText(/without their agreement/)).toBeNull();
    await userEvent.click(dialog.getByRole('radio', { name: /^Manager/ }));
    expect(dialog.getByText(/without their agreement/)).toBeTruthy();
});

test('removing someone asks for a confirmation, then closes', async () => {
    show();
    await userEvent.click(screen.getByRole('button', { name: 'Remove Lou' }));
    const remove = within(screen.getByRole('dialog', { name: 'Remove Lou?' })).getByRole<HTMLButtonElement>('button', {
        name: 'Remove',
    });
    expect(remove.form?.getAttribute('action')).toBe('/family/members/2');

    await userEvent.click(remove);

    expect(screen.queryByRole('dialog')).toBeNull();
});

test('a refused invitation keeps the dialog open and says why', async () => {
    answers['/family/members/invitations'] = { email: 'This person is already a member of the space.' };
    show();
    await userEvent.click(screen.getByRole('button', { name: 'Invite someone' }));
    await userEvent.click(screen.getByRole('button', { name: 'Send the invitation' }));

    expect(screen.getByText('This person is already a member of the space.')).toBeTruthy();
});

const menu = () =>
    within(screen.getByRole('navigation'))
        .getAllByRole('link')
        .map((link) => link.textContent);

test('the menu shows the pages of managers to them only', () => {
    render(<SpaceLayout>content</SpaceLayout>);
    expect(menu()).toEqual(['Home page', 'Item types', 'Shared fields', 'Members', 'Settings', 'Journal']);
    expect(screen.getByRole('link', { name: 'Members' }).getAttribute('aria-current')).toBe('page');

    cleanup();
    Object.assign(page.props.currentSpace.links, {
        itemTypes: null,
        sharedFields: null,
        members: null,
        settings: null,
        journal: null,
    });
    render(<SpaceLayout>content</SpaceLayout>);
    expect(menu()).toEqual(['Home page']);
});

test('the account menu leads to leaving the space', async () => {
    render(<SpaceLayout>content</SpaceLayout>);
    await userEvent.click(screen.getByRole('button', { name: 'Sam' }));

    expect(screen.getByRole('menuitem', { name: 'Leave the space' }).getAttribute('href')).toBe('/family/leave');
});

test('leaving asks to confirm, except for the last manager, who reads why they stay', () => {
    render(<Leave name="Family" canLeave action="/family/leave" />);
    const leave = screen.getByRole<HTMLButtonElement>('button', { name: 'Leave the space' });
    expect(leave.form?.getAttribute('action')).toBe('/family/leave');

    cleanup();
    render(<Leave name="Family" canLeave={false} action="/family/leave" />);
    expect(screen.getByText(/only manager/)).toBeTruthy();
    expect(screen.queryByRole('button')).toBeNull();
});

test('asking a manager says that they must agree', async () => {
    show();
    await userEvent.click(screen.getByRole('button', { name: 'Ask Kim to change' }));
    const dialog = within(screen.getByRole('dialog', { name: 'Change for Kim' }));

    expect(dialog.getByText(/They must agree/)).toBeTruthy();
    expect(dialog.getAllByRole<HTMLInputElement>('radio').map(({ value, checked }) => [value, checked])).toEqual([
        ['member', false],
        ['reader', false],
        ['removal', false],
    ]);
    const send = dialog.getByRole<HTMLButtonElement>('button', { name: 'Send the request' });
    expect(send.form?.getAttribute('action')).toBe('/family/members/1/request');

    await userEvent.click(send);

    expect(screen.queryByRole('dialog')).toBeNull();
});

test('a request that waits is shown, and only the person who asked cancels it', () => {
    show([request]);
    expect(screen.getByText(/Waits for their answer until Jan.* 7/)).toBeTruthy();
    const cancel = screen.getByRole<HTMLButtonElement>('button', { name: 'Cancel the request about Kim' });
    expect([cancel.form?.getAttribute('action'), cancel.form?.getAttribute('method')]).toEqual([
        '/family/members/1/request',
        'delete',
    ]);

    cleanup();
    show([{ ...request, cancel: null, waitsForSuperadmin: true }]);
    expect(screen.getByText('Waits for an administrator of the site')).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Cancel the request about Kim' })).toBeNull();
});

test('the manager it is about answers from the list, until a superadmin decides', () => {
    const mine = { ...request, cancel: null, answer: '/family/agreement/7' };
    show([mine]);
    expect(screen.getByRole('link', { name: 'Answer' }).getAttribute('href')).toBe('/family/agreement/7');

    cleanup();
    show([{ ...mine, waitsForSuperadmin: true }]);
    expect(screen.queryByRole('link', { name: 'Answer' })).toBeNull();
});

test('the page of a request offers only the answers that are possible', () => {
    const buttons = (state: State) => {
        cleanup();
        render(
            <Agreement
                state={state}
                space="Family"
                request={{ asker: 'Sam', change: 'removal', expiresAt: '2027-01-07T17:00:00Z' }}
                answer="/family/agreement/7"
            />,
        );

        return screen
            .queryAllByRole<HTMLButtonElement>('button')
            .map((button) => [button.textContent, button.form?.getAttribute('method')]);
    };

    expect(buttons('ready')).toEqual([
        ['Accept', 'post'],
        ['Refuse', 'delete'],
    ]);
    expect(screen.getByText(/asks to remove you from the space “Family”/)).toBeTruthy();
    expect(buttons('waits_for_superadmin')).toEqual([]);
    expect(buttons('over')).toEqual([]);
    expect(screen.getByText('This request no longer waits.')).toBeTruthy();
});
