// @vitest-environment jsdom
import { act, cleanup, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import type { ComponentProps } from 'react';
import { afterEach, beforeEach, expect, test, vi } from 'vite-plus/test';
import { SpaceLayout } from '../layouts/space-layout';
import Create from '../pages/Spaces/ItemTypes/Create';
import Edit from '../pages/Spaces/ItemTypes/Edit';
import Index from '../pages/Spaces/ItemTypes/Index';

interface Save {
    url: string;
    types: string[];
    finish: () => void;
    fail: () => void;
}

const page = vi.hoisted(() => ({
    url: '/famille/types-d-items/7',
    flash: {},
    props: {
        locale: 'en',
        addresses: {},
        user: { name: 'Sam', superadmin: false },
        currentSpace: { role: 'manager', links: { home: '/famille', itemTypes: '/famille/types-d-items' } },
    },
}));
const saves = vi.hoisted((): Save[] => []);
const reloads = vi.hoisted((): (() => void)[] => []);
const toast = vi.hoisted(() => vi.fn());

vi.mock('sonner', () => ({ toast, Toaster: () => null }));

vi.mock('@inertiajs/react', async (original) => {
    const inertia = await original<{ router: object }>();

    return {
        ...inertia,
        router: {
            ...inertia.router,
            on: () => () => undefined,
            reload: ({ onSuccess }: { onSuccess: () => void }) => reloads.push(onSuccess),
        },
        http: {
            getClient: () => ({
                request: ({ url, data }: { url: string; data: { types: string[] } }) =>
                    new Promise<void>((finish, fail) => saves.push({ url, types: data.types, finish, fail })),
            }),
        },
        Form: (await import('./form')).formWithErrors({ address: 'Another item type has this address.' }),
        Link: (props: ComponentProps<'a'>) => <a {...props} />,
        usePage: () => page,
    };
});

beforeEach(() => {
    vi.stubGlobal('matchMedia', () => ({ addEventListener: vi.fn(), removeEventListener: vi.fn() }));
});

afterEach(() => {
    cleanup();
    vi.unstubAllGlobals();
    saves.length = 0;
    reloads.length = 0;
    toast.mockClear();
    page.props.locale = 'en';
});

const itemType = (id: string, name: string, icon = 'book') => ({
    id,
    name,
    address: name.toLowerCase(),
    icon,
    fields: 1,
    link: `/family/item-types/${id}`,
    fieldsLink: `/family/item-types/${id}/fields`,
});
const books = itemType('b', 'Books');
const records = itemType('r', 'Records', 'disc-3');
const games = itemType('g', 'Games', 'unknown');
const links = { create: '/family/item-types/create', order: '/family/item-types/order' };
const names = () =>
    screen
        .getAllByRole('row')
        .slice(1)
        .map((row) => within(row).getAllByRole('cell')[1].textContent);

test('an empty list explains what a type is and offers to create one', () => {
    render(<Index types={[]} links={links} />);

    expect(screen.getByText(/describes something that the space collects/)).toBeTruthy();
    expect(screen.getByRole('link', { name: 'Create an item type' }).getAttribute('href')).toBe(links.create);
    expect(screen.queryByRole('table')).toBeNull();
});

test('the list shows each type, and one alone has no order to change', () => {
    render(<Index types={[books]} links={links} />);

    expect(screen.getAllByRole('cell').map((cell) => cell.textContent)).toEqual([
        'Books',
        'books',
        '1',
        'ChangeDelete',
    ]);
    expect(screen.getByRole('link', { name: 'Change Books' }).getAttribute('href')).toBe(books.link);
    expect(screen.getByRole('link', { name: 'Fields of Books' }).getAttribute('href')).toBe(books.fieldsLink);
    expect(screen.queryByRole('button', { name: /^Move/ })).toBeNull();
});

const press = (name: string) => userEvent.click(screen.getByRole('button', { name }));

test('the buttons change the order, save it at once and keep the focus', async () => {
    render(<Index types={[books, records, games]} links={links} />);
    const down = () => screen.getByRole('button', { name: 'Move Books down' });

    await press('Move Books up');
    expect(saves).toHaveLength(0);
    down().focus();
    await userEvent.keyboard('{Enter}');

    expect(names()).toEqual(['Records', 'Books', 'Games']);
    expect(saves.map(({ url, types }) => [url, types])).toEqual([[links.order, ['r', 'b', 'g']]]);
    expect(document.activeElement).toBe(down());
    expect(screen.getByText('Books: position 2 of 3').getAttribute('role')).toBe('status');

    // At the end of the list, the button does nothing more but keeps the focus.
    await userEvent.keyboard('{Enter}{Enter}');
    expect(names()).toEqual(['Records', 'Games', 'Books']);
    expect(document.activeElement).toBe(down());
    expect(down().getAttribute('aria-disabled')).toBe('true');
});

test('changes made while one is saved leave together, once it is done', async () => {
    const { rerender } = render(<Index types={[books, records, games]} links={links} />);
    await press('Move Books down');
    await press('Move Books down');
    await press('Move Records down');
    expect(saves).toHaveLength(1);

    // Meanwhile, the list comes with a type that someone else just created...
    const movies = itemType('m', 'Movies');
    rerender(<Index types={[records, books, games, movies]} links={links} />);
    await act(async () => saves[0].finish());

    expect(names()).toEqual(['Games', 'Records', 'Books', 'Movies']);
    expect(saves.map(({ types }) => types)).toEqual([
        ['r', 'b', 'g'],
        ['g', 'r', 'b'],
    ]);
    expect(reloads).toHaveLength(0);

    // Then the list follows the server again.
    await act(async () => saves[1].finish());
    act(() => reloads[0]());
    expect(names()).toEqual(['Records', 'Books', 'Games', 'Movies']);
});

test('opening another page neither stops the saves nor brings the list back', async () => {
    const { unmount } = render(<Index types={[books, records, games]} links={links} />);
    await press('Move Books down');
    await press('Move Books down');
    unmount();

    await act(async () => saves[0].finish());
    await act(async () => saves[1].finish());

    expect(saves[1].types).toEqual(['r', 'g', 'b']);
    expect(reloads).toHaveLength(0);
    expect(toast).not.toHaveBeenCalled();
});

test('an order that is not saved goes back, with a message', async () => {
    render(<Index types={[books, records]} links={links} />);
    await press('Move Records up');
    await act(async () => saves[0].fail());

    expect(names()).toEqual(['Books', 'Records']);
    expect(document.activeElement).toBe(screen.getByRole('button', { name: 'Move Records up' }));
    expect(toast).toHaveBeenCalledWith('The order was not saved. Try again.');
    expect(screen.getByText('Records: position 2 of 2')).toBeTruthy();
});

test('deleting a type asks for a confirmation', async () => {
    render(<Index types={[books, records]} links={links} />);
    await userEvent.click(screen.getByRole('button', { name: 'Delete Books' }));

    const dialog = within(screen.getByRole('dialog', { name: 'Delete Books?' }));
    expect(dialog.getByText(/fields of this item type are deleted/)).toBeTruthy();
    const { form } = dialog.getByRole<HTMLButtonElement>('button', { name: 'Delete' });
    expect([form?.getAttribute('action'), form?.getAttribute('method')]).toEqual([books.link, 'delete']);
});

const form = {
    icons: [
        { name: 'book', title: 'Livre' },
        { name: 'chess-knight', title: 'Échecs' },
        { name: 'disc-3', title: 'Disque' },
    ],
    hasGender: true,
    list: '/famille/types-d-items',
};
const field = (label: string) => screen.getByLabelText<HTMLInputElement>(label);
const sent = () => {
    const button = screen.getByRole<HTMLButtonElement>('button', { name: /^(Save|Create the item type)$/ });

    return Object.fromEntries(new FormData(button.form!));
};

test('the address follows the plural name until someone changes it', async () => {
    render(<Create {...form} />);

    await userEvent.type(field('Plural name'), 'Bandes dessinées');
    expect(field('Address').value).toBe('bandes-dessinees');

    await userEvent.clear(field('Address'));
    await userEvent.type(field('Address'), 'bd');
    await userEvent.type(field('Plural name'), ' rares');
    expect(field('Address').value).toBe('bd');
    expect(screen.getByText('Another item type has this address.')).toBeTruthy();
});

test('only a language with genders asks for it', () => {
    render(<Create {...form} />);
    expect(
        screen.getAllByRole<HTMLInputElement>('radio', { name: /^(Masc|Fem)/ }).map((radio) => radio.checked),
    ).toEqual([false, false]);

    cleanup();
    render(<Create {...form} hasGender={false} />);
    expect(screen.queryByRole('radio', { name: 'Masculine' })).toBeNull();
});

test('the icons can be searched without accents, and the one chosen is sent even when hidden', async () => {
    render(<Create {...form} />);
    const shown = () => within(screen.getByRole('radiogroup', { name: 'Icon' })).queryAllByRole('radio');
    expect(shown()).toHaveLength(3);
    expect(sent().icon).toBeUndefined();

    await userEvent.type(field('Search for an icon'), 'echec');
    expect(shown().map((icon) => icon.getAttribute('aria-label'))).toEqual(['Échecs']);
    await userEvent.click(shown()[0]);
    expect(screen.getByText('Chosen: Échecs')).toBeTruthy();

    await userEvent.clear(field('Search for an icon'));
    await userEvent.type(field('Search for an icon'), 'zzz');
    expect(shown()).toHaveLength(0);
    expect(screen.getByText('No icon matches this search.')).toBeTruthy();
    expect(sent().icon).toBe('chess-knight');
});

test('the form of a type starts with its choices and warns about its address', async () => {
    const current = {
        pluralName: 'Figurines',
        singularName: 'Figurine',
        address: 'figurines',
        gender: 'feminine' as const,
        icon: 'disc-3',
    };
    render(<Edit {...form} itemType={current} action="/famille/types-d-items/7" />);

    expect(sent()).toEqual({
        plural_name: 'Figurines',
        singular_name: 'Figurine',
        gender: 'feminine',
        address: 'figurines',
        icon: 'disc-3',
    });
    expect(screen.getByText('If you change it, links to the old address will stop working.')).toBeTruthy();
    await userEvent.type(field('Plural name'), ' rares');
    expect(field('Address').value).toBe('figurines');

    cleanup();
    render(<Edit {...form} itemType={{ ...current, gender: null }} action="/famille/types-d-items/7" />);
    expect(sent().gender).toBeUndefined();
});

test('the form of a type keeps the list current in the menu', () => {
    render(<SpaceLayout>content</SpaceLayout>);

    const links = within(screen.getByRole('navigation')).getAllByRole('link');
    expect(links.map((link) => [link.textContent, link.getAttribute('aria-current')])).toEqual([
        ['Home page', null],
        ['Item types', 'page'],
    ]);
});
