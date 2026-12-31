// @vitest-environment jsdom
import { cleanup, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import type { ComponentProps } from 'react';
import { afterEach, expect, test, vi } from 'vite-plus/test';
import type { FieldKind, TypeField } from '../components/field-form';
import Create from '../pages/Spaces/Fields/Create';
import Edit from '../pages/Spaces/Fields/Edit';
import Index from '../pages/Spaces/Fields/Index';

const saves = vi.hoisted((): { url: string; data: unknown }[] => []);
const answers = vi.hoisted((): Record<string, Record<string, string>> => ({}));

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<object>()),
    http: { getClient: () => ({ request: async (save: { url: string; data: unknown }) => saves.push(save) }) },
    router: { reload: () => undefined },
    Form: (await import('./form')).formWithAnswers(answers),
    Link: (props: ComponentProps<'a'>) => <a {...props} />,
    usePage: () => ({ props: { locale: 'en' } }),
}));

afterEach(() => {
    cleanup();
    saves.length = 0;
    for (const action of Object.keys(answers)) delete answers[action];
});

const page = '/family/item-types/b/fields';
const row = (id: string, name: string, others = {}) => ({
    id,
    name,
    address: id,
    kind: 'Text',
    settings: [],
    required: false,
    shared: null,
    link: `${page}/${id}`,
    ...others,
});
const name = row('n', 'Name', { required: true });
const price = row('p', 'Price', {
    kind: 'Number',
    settings: [
        { label: 'Decimals', value: '2' },
        { label: 'Minimum', value: '0' },
    ],
});
const list = {
    itemType: 'Books',
    links: { create: `${page}/create`, addShared: '/family/item-types/b/shared-fields', order: `${page}/order` },
};
const texts = () => screen.getAllByRole('cell').map((cell) => cell.textContent);

test('the only field of a type has no order and no button to delete it', () => {
    render(<Index {...list} fields={[name]} />);

    expect(texts()).toEqual(['Namen', 'Text', 'Yes', 'Change']);
    expect(screen.getByText(/keeps at least one field/)).toBeTruthy();
});

test('a field to add is a new one or a shared one', async () => {
    render(<Index {...list} fields={[name]} />);
    screen.getByRole('button', { name: 'Add a field' }).focus();
    await userEvent.keyboard('{Enter}');

    const choices = screen.getAllByRole('menuitem').map((item) => [item.textContent, item.getAttribute('href')]);
    expect(choices).toEqual([
        ['New field', list.links.create],
        ['Shared field', list.links.addShared],
    ]);
});

const sends = (dialog: string, button: string) => {
    const { form } = within(screen.getByRole('dialog', { name: dialog })).getByRole<HTMLButtonElement>('button', {
        name: button,
    });

    return [form?.getAttribute('action'), form?.getAttribute('method')];
};

test('a shared field is marked, and removed instead of deleted', async () => {
    const location = row('l', 'Location', { shared: 'Shared: 2 item types' });
    render(<Index {...list} fields={[name, location]} />);

    expect(texts()[6]).toBe('LocationlShared: 2 item types');
    expect(screen.queryByRole('button', { name: 'Delete Location' })).toBeNull();
    await userEvent.click(screen.getByRole('button', { name: 'Remove Location' }));
    expect(sends('Remove Location from this item type?', 'Remove')).toEqual([location.link, 'delete']);
});

test('the list shows the settings of each field, saves its order and asks before a deletion', async () => {
    render(<Index {...list} fields={[name, price]} />);

    expect(texts().slice(6)).toEqual(['Pricep', 'NumberDecimals: 2Minimum: 0', 'No', 'ChangeDelete']);
    expect(screen.queryByText(/keeps at least one field/)).toBeNull();

    await userEvent.click(screen.getByRole('button', { name: 'Move Price up' }));
    expect(saves).toEqual([expect.objectContaining({ url: list.links.order, data: { fields: ['p', 'n'] } })]);

    await userEvent.click(screen.getByRole('button', { name: 'Delete Price' }));
    expect(sends('Delete Price?', 'Delete')).toEqual([price.link, 'delete']);
});

test('two fields with the same name are told apart by their address', () => {
    render(<Index {...list} fields={[name, price, row('q', 'Price')]} />);

    for (const button of ['Move Price (p) up', 'Delete Price (p)', 'Delete Price (q)', 'Delete Name']) {
        expect(screen.getByRole('button', { name: button })).toBeTruthy();
    }
    expect(screen.getByRole('link', { name: 'Change Price (q)' })).toBeTruthy();
});

const kind = (value: FieldKind['value'], longest: number | null = null) => ({ value, title: value, help: '', longest });
const kinds = [
    kind('text', 255),
    kind('long_text', 10_000),
    kind('number'),
    kind('year'),
    kind('date'),
    kind('duration'),
    kind('link'),
    kind('yes_no'),
];
const sent = () => {
    const button = screen.getByRole<HTMLButtonElement>('button', { name: /^(Save|Add the field)$/ });

    return Object.fromEntries(new FormData(button.form!));
};
const choose = (value: string) => userEvent.click(screen.getByRole('radio', { name: value }));

test('a new field shows only the settings of its kind', async () => {
    render(<Create itemType="Books" kinds={kinds} list={page} />);
    const always = ['name', 'address', 'help'];
    expect(Object.keys(sent()).toSorted()).toEqual(always.toSorted());

    for (const [value, settings] of [
        ['text', ['max_length', 'format']],
        ['long_text', ['max_length']],
        ['number', ['decimals', 'minimum', 'maximum']],
        ['year', []],
        ['date', []],
        ['duration', []],
        ['link', []],
        ['yes_no', []],
    ] as const) {
        await choose(value);
        expect(Object.keys(sent()).toSorted(), value).toEqual([...always, 'kind', ...settings].toSorted());
        // A form doesn't send a box that isn't checked...
        expect(screen.queryByRole('checkbox', { name: 'Several values' }) !== null, value).toBe(value === 'link');
        expect(screen.queryByRole('checkbox', { name: 'Required' }) !== null, value).toBe(value !== 'yes_no');
    }
});

test('a setting does not follow to another kind', async () => {
    render(<Create itemType="Books" kinds={kinds} list={page} />);
    await choose('text');
    await userEvent.type(screen.getByLabelText('Maximum length'), '20');
    await choose('long_text');

    expect(sent().max_length).toBe('');
});

test('another kind clears the errors of the previous one, and no other', async () => {
    answers[page] = { name: 'Missing.', max_length: 'Too long.' };
    render(<Create itemType="Books" kinds={kinds} list={page} />);
    await choose('text');
    await userEvent.click(screen.getByRole('button', { name: 'Add the field' }));
    expect(screen.getByText('Too long.')).toBeTruthy();
    await choose('long_text');

    expect(screen.queryByText('Too long.')).toBeNull();
    expect(screen.getByText('Missing.')).toBeTruthy();
});

test('the address of a new field follows its name', async () => {
    render(<Create itemType="Books" kinds={kinds} list={page} />);
    await userEvent.type(screen.getByLabelText('Name'), 'Année de parution');

    expect(sent().address).toBe('annee-de-parution');
});

const field: TypeField = {
    name: 'Price',
    address: 'price',
    help: 'In dollars',
    required: true,
    maxLength: null,
    format: null,
    decimals: 2,
    minimum: '-1.5',
    maximum: null,
    several: null,
};

test('the form of a field starts with its choices, without its kind', async () => {
    render(
        <Edit
            itemType="Books"
            field={field}
            sharedBy={null}
            sharing={null}
            kinds={[kind('number')]}
            action={price.link}
            list={page}
        />,
    );

    expect(sent()).toEqual({
        name: 'Price',
        address: 'price',
        help: 'In dollars',
        required: '1',
        decimals: '2',
        minimum: '-1.5',
        maximum: '',
    });
    expect(screen.getByText('The kind of a field never changes.')).toBeTruthy();
    expect(screen.getByText('If you change it, links to the old address will stop working.')).toBeTruthy();
    expect(screen.getByText(/change no existing item/)).toBeTruthy();
    expect(screen.queryByText(/This field is shared/)).toBeNull();
    await userEvent.type(screen.getByLabelText('Name'), ' paid');
    expect(sent().address).toBe('price');
});

const used = [
    { id: 'b', name: 'Books' },
    { id: 'r', name: 'Records' },
];

test('the form of a shared field names the types that it changes', async () => {
    answers[price.link] = { types: 'Someone just added this field to Records.' };
    const form = { itemType: 'Books', sharing: null, field, kinds: [kind('number')], action: price.link, list: page };
    render(<Edit {...form} sharedBy={used} />);

    expect(screen.getAllByRole('listitem').map((item) => item.textContent)).toEqual(['Books', 'Records']);
    expect(screen.getByText('Only its place and “Required” are specific to each item type.')).toBeTruthy();
    expect(screen.getByRole<HTMLInputElement>('checkbox', { name: 'Required' }).checked).toBe(true);

    const save = screen.getByRole<HTMLButtonElement>('button', { name: 'Save' });
    expect(new FormData(save.form!).getAll('types[]')).toEqual(['b', 'r']);
    await userEvent.click(save);
    expect(screen.getByRole('alert').textContent).toBe(answers[price.link].types);
});

test('a field that belongs to its type can be shared, after a confirmation', async () => {
    const form = { itemType: 'Books', field, kinds: [kind('number')], action: price.link, list: page };
    const { rerender } = render(<Edit {...form} sharedBy={null} sharing={`${price.link}/sharing`} />);
    await userEvent.click(screen.getByRole('button', { name: 'Share' }));

    expect(sends('Share Price?', 'Share')).toEqual([`${price.link}/sharing`, 'post']);
    expect(screen.getByText(/this cannot be undone/)).toBeTruthy();

    rerender(<Edit {...form} sharedBy={used} sharing={null} />);
    expect(screen.queryByText('Share this field')).toBeNull();
});

test('each error is under its control', async () => {
    answers[price.link] = { minimum: 'Too high.', maximum: 'Too long.', decimals: 'Too many.' };
    render(
        <Edit
            itemType="Books"
            field={field}
            sharedBy={null}
            sharing={null}
            kinds={[kind('number')]}
            action={price.link}
            list={page}
        />,
    );
    await userEvent.click(screen.getByRole('button', { name: 'Save' }));
    const described = (element: HTMLElement) =>
        (element.getAttribute('aria-describedby') ?? '')
            .split(' ')
            .map((id) => document.getElementById(id)?.textContent);

    expect(described(screen.getByLabelText('Minimum'))).toContain('Too high.');
    expect(described(screen.getByLabelText('Maximum'))).toContain('Too long.');
    expect(described(screen.getByRole('radiogroup', { name: 'Decimals' }))).toContain('Too many.');
});
