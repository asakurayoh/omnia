// @vitest-environment jsdom
import { cleanup, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import type { ComponentProps } from 'react';
import { afterEach, beforeEach, expect, test, vi } from 'vite-plus/test';
import { MainLayout } from '../layouts/main-layout';
import Installation from '../pages/Admin/Installation';
import Create from '../pages/Admin/Spaces/Create';
import Edit from '../pages/Admin/Spaces/Edit';
import Index from '../pages/Admin/Spaces/Index';

const page = vi.hoisted(() => ({
    url: '/admin/spaces/1',
    flash: {} as Record<string, unknown>,
    props: {
        locale: 'en',
        siteName: 'Chez Ann',
        addresses: {
            signOut: '/logout',
            adminSpaces: '/admin/spaces',
            adminNewSpace: '/admin/spaces/create',
            adminInstallation: '/admin/settings',
        },
        user: { name: 'Ann Roy', superadmin: true },
    },
}));

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<object>()),
    Head: ({ title }: { title: string }) => <title>{title}</title>,
    Form: (await import('./form')).formWithErrors({
        address: 'Another space has this address.',
        name: "This isn't the name of the space.",
    }),
    Link: (props: ComponentProps<'a'>) => <a {...props} />,
    usePage: () => page,
}));

const space = {
    id: '1',
    name: 'Famille',
    address: 'famille',
    language: 'fr' as const,
    state: 'open' as const,
    eraseOn: null,
    canRestore: false,
    managers: ['Sam Côté', 'Kim Tran'],
    members: 4,
    invitation: null,
    requests: [],
    links: {
        edit: '/admin/spaces/1',
        closure: '/admin/spaces/1/closure',
        deletion: '/admin/spaces/1/deletion',
        manager: '/admin/spaces/1/manager',
        visit: '/admin/spaces/1/visit',
    },
};

beforeEach(() => {
    vi.stubGlobal('matchMedia', () => ({ addEventListener: vi.fn(), removeEventListener: vi.fn() }));
});

afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
    page.props.user.superadmin = true;
    page.flash = {};
});

const field = (label: string) => screen.getByLabelText<HTMLInputElement>(label);

test('an empty list explains what a space is and offers to create one', () => {
    render(<Index spaces={[]} />);

    expect(screen.getByText(/belongs to a family, a friend or a club/)).toBeTruthy();
    expect(screen.getByRole('link', { name: 'Create a space' }).getAttribute('href')).toBe('/admin/spaces/create');
});

test('the list shows the address, the language and the state of a space', () => {
    render(<Index spaces={[{ ...space, state: 'closed' }]} />);

    expect(screen.getAllByRole('cell').map((cell) => cell.textContent)).toEqual([
        'Famille',
        '/famille',
        'French',
        'Sam Côté, Kim Tran',
        '4',
        'Closed',
        'Enter',
    ]);
    expect(screen.getByRole('link', { name: 'Famille' }).getAttribute('href')).toBe('/admin/spaces/1');
});

test('a space opens from the list and from its page, unless it is being deleted', () => {
    const enter = () => screen.queryByRole<HTMLButtonElement>('button', { name: 'Enter “Famille”' });

    for (const page of [
        (eraseOn: string | null) => <Index spaces={[{ ...space, eraseOn }]} />,
        (eraseOn: string | null) => <Edit space={{ ...space, eraseOn }} />,
    ]) {
        const { rerender, unmount } = render(page(null));
        const form = enter()?.form;
        expect([form?.getAttribute('action'), form?.getAttribute('method')]).toEqual(['/admin/spaces/1/visit', 'post']);

        rerender(page('January 30, 2027'));
        expect(enter()).toBeNull();
        unmount();
    }
});

const invitation = { email: 'sam@example.com', expiresAt: '2027-01-07T17:00:00Z', expired: false };

test('without a manager, the list shows the invitation that waits', () => {
    const { rerender } = render(<Index spaces={[{ ...space, managers: [], members: 0, invitation }]} />);
    expect(screen.getByText('sam@example.com was invited')).toBeTruthy();

    rerender(<Index spaces={[{ ...space, managers: [], members: 0, invitation: { ...invitation, expired: true } }]} />);
    expect(screen.getByText('The invitation of sam@example.com expired')).toBeTruthy();

    rerender(<Index spaces={[{ ...space, managers: [], members: 0 }]} />);
    expect(screen.getByText('Nobody invited')).toBeTruthy();
});

test('a new space asks for the email of its manager', () => {
    render(<Create />);

    expect(field('Email of the manager').name).toBe('manager_email');
});

test('the first invitation can be sent again, cancelled or corrected until there is a manager', () => {
    const { rerender } = render(<Edit space={{ ...space, managers: [], invitation }} />);
    const methodOf = (name: string) => {
        const form = screen.getByRole<HTMLButtonElement>('button', { name }).form;

        return [form?.getAttribute('action'), form?.getAttribute('method')];
    };

    expect(screen.getByText(/sam@example.com was invited/)).toBeTruthy();
    expect(methodOf('Send again')).toEqual(['/admin/spaces/1/manager', 'put']);
    expect(methodOf('Cancel the invitation')).toEqual(['/admin/spaces/1/manager', 'delete']);
    expect(methodOf('Send the invitation')).toEqual(['/admin/spaces/1/manager', 'post']);

    rerender(<Edit space={space} />);
    expect(screen.queryByRole('heading', { name: 'First manager' })).toBeNull();
});

test('the address follows the name until someone changes it', async () => {
    render(<Create />);
    expect(screen.getByText('Another space has this address.')).toBeTruthy();

    await userEvent.type(field('Name'), 'Côté');
    expect(field('Address').value).toBe('cote');

    await userEvent.type(field('Address'), '-roy');
    await userEvent.type(field('Name'), ' Gagnon');
    expect(field('Address').value).toBe('cote-roy');

    await userEvent.clear(field('Address'));
    await userEvent.type(field('Name'), '!');
    expect(field('Address').value).toBe('cote-gagnon');
});

test('the address of a space stays when its name changes, and the page warns about old links', async () => {
    render(<Edit space={space} />);

    await userEvent.type(field('Name'), ' Roy');

    expect(field('Address').value).toBe('famille');
    expect(screen.getByText(/links to the old address will stop working/)).toBeTruthy();
});

test('closing a space asks for a confirmation', async () => {
    render(<Edit space={space} />);
    await userEvent.click(screen.getByRole('button', { name: 'Close the space' }));

    const form = screen.getByRole('dialog', { name: 'Close this space?' }).querySelector('form');
    expect(form?.getAttribute('action')).toBe('/admin/spaces/1/closure');
});

test('a closed space can be reopened', () => {
    render(<Edit space={{ ...space, state: 'closed' }} />);

    expect(screen.getByRole('button', { name: 'Reopen the space' })).toBeTruthy();
    expect(screen.queryByRole('button', { name: 'Close the space' })).toBeNull();
});

test('the list shows when a space being deleted will be erased, rather than its state', () => {
    render(<Index spaces={[{ ...space, eraseOn: 'January 30, 2027' }]} />);

    expect(screen.getAllByRole('cell').at(-2)?.textContent).toBe(
        'Being deletedIts data will be erased on January 30, 2027',
    );
});

test('deleting a space asks for its name', async () => {
    render(<Edit space={space} />);
    await userEvent.click(screen.getByRole('button', { name: 'Delete the space' }));

    const dialog = screen.getByRole('dialog', { name: 'Delete this space?' });
    expect(dialog.querySelector('form')?.getAttribute('action')).toBe('/admin/spaces/1/deletion');
    const name = within(dialog).getByLabelText<HTMLInputElement>('To confirm, type the name of the space: Famille');
    expect(name.name).toBe('name');
    expect(within(dialog).getByText("This isn't the name of the space.")).toBeTruthy();
});

test('a space being deleted can only be restored, until its date', () => {
    const deleted = { ...space, eraseOn: 'January 30, 2027', canRestore: true };
    const { rerender } = render(<Edit space={deleted} />);

    expect(screen.getByText(/will be erased on January 30, 2027/)).toBeTruthy();
    expect(screen.getAllByRole('button').map((button) => button.textContent)).toEqual(['Restore the space']);
    const form = screen.getByRole('button', { name: 'Restore the space' }).closest('form');
    expect(form?.getAttribute('action')).toBe('/admin/spaces/1/deletion');

    rerender(<Edit space={{ ...deleted, canRestore: false }} />);
    expect(screen.queryByRole('button')).toBeNull();
    expect(screen.getByText(/too late to restore/)).toBeTruthy();
});

test('the settings show the name and the language of the main site', () => {
    render(<Installation name="Chez Ann" language="fr" />);

    expect(document.title).toBe('Installation settings · Chez Ann');
    expect(field('Name of the main site').value).toBe('Chez Ann');
    expect(screen.getByRole<HTMLInputElement>('radio', { name: 'Français' }).checked).toBe(true);
});

test('only superadmins find the administration in the account menu', async () => {
    const open = async () => {
        render(<MainLayout>content</MainLayout>);
        await userEvent.click(screen.getByRole('button', { name: 'Ann Roy' }));

        return screen.getAllByRole('menuitem').map((item) => item.textContent);
    };

    expect(await open()).toContain('Administration');

    cleanup();
    page.props.user.superadmin = false;
    expect(await open()).not.toContain('Administration');
});

test('the message of the last action shows', async () => {
    page.flash = { toast: 'The space was created.' };
    render(<MainLayout>content</MainLayout>);

    expect(await screen.findByText('The space was created.')).toBeTruthy();
});

test('a superadmin sees the requests about managers, and confirms before accepting', async () => {
    const request = {
        name: 'Kim Tran',
        asker: 'Sam Côté',
        change: 'removal' as const,
        refused: true,
        decision: '/admin/spaces/1/requests/7',
    };
    const requests = [
        { ...request, id: '7' },
        { ...request, id: '8', name: 'Lou Gagnon', refused: false },
    ];
    render(<Index spaces={[{ ...space, requests }]} />);
    expect(screen.getByText('Requests to decide: 2')).toBeTruthy();

    cleanup();
    render(<Edit space={{ ...space, requests }} />);
    expect(screen.getAllByText('Request of Sam Côté: Be removed from the space')).toHaveLength(2);
    expect(screen.getByText('Kim Tran refused.')).toBeTruthy();
    expect(screen.getByText("Lou Gagnon didn't answer within 7 days.")).toBeTruthy();
    const target = (button: HTMLButtonElement) => [
        button.form?.getAttribute('action'),
        button.form?.getAttribute('method'),
    ];
    expect(target(screen.getByRole('button', { name: 'Refuse the request about Kim Tran' }))).toEqual([
        '/admin/spaces/1/requests/7',
        'delete',
    ]);

    await userEvent.click(screen.getByRole('button', { name: 'Accept the request about Kim Tran' }));
    const dialog = within(screen.getByRole('dialog', { name: 'Accept the request about Kim Tran?' }));
    expect(target(dialog.getByRole('button', { name: 'Accept the request' }))).toEqual([
        '/admin/spaces/1/requests/7',
        'post',
    ]);
});
