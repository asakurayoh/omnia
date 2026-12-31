// @vitest-environment jsdom
import { cleanup, render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import type { ComponentProps } from 'react';
import { afterEach, expect, test, vi } from 'vite-plus/test';
import type { FieldKind } from '../components/field-form';
import AddShared from '../pages/Spaces/Fields/AddShared';
import Create from '../pages/Spaces/SharedFields/Create';
import Edit from '../pages/Spaces/SharedFields/Edit';
import Index from '../pages/Spaces/SharedFields/Index';

const answers = vi.hoisted((): Record<string, Record<string, string>> => ({}));

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<object>()),
    Form: (await import('./form')).formWithAnswers(answers),
    Link: (props: ComponentProps<'a'>) => <a {...props} />,
    usePage: () => ({ props: { locale: 'en' } }),
}));

afterEach(() => {
    cleanup();
    for (const action of Object.keys(answers)) delete answers[action];
});

const page = '/family/shared-fields';
const used = (...names: string[]) => names.map((name) => ({ id: name.toLowerCase(), name }));
const row = (id: string, name: string, types = used()) => ({
    id,
    name,
    address: id,
    kind: 'Text',
    settings: [],
    types,
    link: `${page}/${id}`,
});

test('without a shared field, the page explains what one is', () => {
    render(<Index fields={[]} create={`${page}/create`} />);

    expect(screen.queryByRole('table')).toBeNull();
    expect(screen.getByText(/means the same thing in several item types/)).toBeTruthy();
    expect(screen.getByRole('link', { name: 'Create a shared field' }).getAttribute('href')).toBe(`${page}/create`);
});

test('the list has the types that use each field, and a deletion names them', async () => {
    render(<Index fields={[row('l', 'Location', used('Books', 'Records')), row('s', 'Shelf')]} create={page} />);
    const texts = screen.getAllByRole('cell').map((cell) => cell.textContent);
    expect([texts[2], texts[6]]).toEqual(['Books, Records', 'None']);

    await userEvent.click(screen.getByRole('button', { name: 'Delete Location' }));
    const dialog = screen.getByRole('dialog', { name: 'Delete Location?' });
    expect(within(dialog).getByText(/lose this field: Books, Records\./)).toBeTruthy();
    const { form } = within(dialog).getByRole<HTMLButtonElement>('button', { name: 'Delete' });
    expect([form?.getAttribute('action'), form?.getAttribute('method')]).toEqual([`${page}/l`, 'delete']);
    expect(new FormData(form!).getAll('types[]')).toEqual(['books', 'records']);
    await userEvent.click(within(dialog).getByRole('button', { name: 'Cancel' }));

    await userEvent.click(screen.getByRole('button', { name: 'Delete Shelf' }));
    expect(screen.getByText('No item type uses this field. This cannot be undone.')).toBeTruthy();
});

test('two fields with the same name and address are told apart by their types', () => {
    const twins = [row('l', 'Location', used('Books')), row('l', 'Location', used('Records'))];
    render(<Index fields={twins.map((field, index) => ({ ...field, id: String(index) }))} create={page} />);

    expect(screen.getByRole('button', { name: 'Delete Location (l, Text, Books)' })).toBeTruthy();
    expect(screen.getByRole('button', { name: 'Delete Location (l, Text, Records)' })).toBeTruthy();
});

test('a deletion that would reach another type says so, and stays open', async () => {
    answers[`${page}/l`] = { types: 'Someone just added this field to Records.' };
    render(<Index fields={[row('l', 'Location', used('Books'))]} create={page} />);
    await userEvent.click(screen.getByRole('button', { name: 'Delete Location' }));
    const dialog = within(screen.getByRole('dialog'));
    await userEvent.click(dialog.getByRole('button', { name: 'Delete' }));

    expect(dialog.getByRole('alert').textContent).toBe('Someone just added this field to Records.');
});

const text: FieldKind = { value: 'text', title: 'Text', help: '', longest: 255 };

test('the forms of a shared field never ask whether it is required', async () => {
    render(<Create kinds={[text]} list={page} />);
    await userEvent.click(screen.getByRole('radio', { name: 'Text' }));
    expect(screen.queryByRole('checkbox', { name: 'Required' })).toBeNull();
    expect(screen.getByRole('button', { name: 'Create the field' })).toBeTruthy();
    cleanup();

    const settings = { maxLength: null, format: null, decimals: null, minimum: null, maximum: null, several: null };
    const field = { name: 'Location', address: 'location', help: null, ...settings };
    render(<Edit field={field} sharedBy={used('Books')} kinds={[text]} action={`${page}/l`} list={page} />);
    expect(screen.queryByRole('checkbox', { name: 'Required' })).toBeNull();
    expect(screen.getAllByRole('listitem').map((item) => item.textContent)).toEqual(['Books']);
    expect(screen.queryByText(/specific to each item type/)).toBeNull();
    cleanup();

    render(<Edit field={field} sharedBy={[]} kinds={[text]} action={`${page}/l`} list={page} />);
    expect(screen.getByText('No item type uses this field.')).toBeTruthy();
});

const add = { itemType: 'Books', action: '/family/item-types/b/shared-fields', list: '/fields', sharedFields: page };

test('a type adds one of the shared fields that it misses', async () => {
    answers[add.action] = { field: 'Same address.' };
    const signed = { ...row('s', 'Signed'), kind: 'Yes/no', canBeRequired: false };
    const settings = [{ label: 'Maximum length', value: '50' }];
    const location = { ...row('l', 'Location', used('Records')), settings, canBeRequired: true };
    render(<AddShared {...add} fields={[location, signed]} />);

    expect(screen.getByText('l · Text · Maximum length: 50 · Item types: Records')).toBeTruthy();
    await userEvent.click(screen.getByRole('radio', { name: /^Location/ }));
    await userEvent.click(screen.getByRole('checkbox', { name: 'Required' }));
    const button = screen.getByRole<HTMLButtonElement>('button', { name: 'Add the field' });
    expect(Object.fromEntries(new FormData(button.form!))).toEqual({ field: 'l', required: '1' });

    await userEvent.click(button);
    expect(screen.getByText('Same address.')).toBeTruthy();
    await userEvent.click(screen.getByRole('radio', { name: /^Signed/ }));
    expect(screen.queryByText('Same address.')).toBeNull();
    expect(screen.queryByRole('checkbox', { name: 'Required' })).toBeNull();
});

test('without a shared field to add, the page leads to where they are created', () => {
    render(<AddShared {...add} fields={[]} />);

    expect(screen.queryByRole('radio')).toBeNull();
    expect(screen.getByRole('link', { name: 'Shared fields' }).getAttribute('href')).toBe(page);
});
