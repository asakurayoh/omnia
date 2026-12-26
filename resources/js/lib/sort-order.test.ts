import { afterEach, describe, expect, it, vi } from 'vite-plus/test';

import { translator } from '@/lib/i18n';
import { directionsOf, everyOrder, orderBy, rememberOrder, sortName } from '@/lib/sort-order';
import type { ListSort, PropertyKind, SortChoice, SortDirection } from '@/types';

const choice = (by: string, kind: PropertyKind, direction: SortDirection, label: string | null = by): SortChoice => ({
    by,
    kind,
    direction,
    label,
});

const sort: ListSort = {
    by: 'created',
    direction: 'desc',
    choices: [
        choice('created', 'date', 'desc', null),
        choice('title', 'text', 'asc', null),
        choice('property_title', 'text', 'asc', 'Name'),
        choice('year', 'number', 'asc', 'Year'),
        choice('read', 'boolean', 'desc', 'Read'),
    ],
};

describe('sortName', () => {
    it('names the fixed choices, and a property by its own label, even with the slug of one', () => {
        const names = (locale: 'en' | 'fr') => sort.choices.map((choice) => sortName(choice, translator(locale)));

        expect(names('en')).toEqual(['Date added', 'Title', 'Name', 'Year', 'Read']);
        expect(names('fr')).toEqual(['Date d’ajout', 'Titre', 'Name', 'Year', 'Read']);
    });
});

describe('directionsOf', () => {
    it('starts with the usual direction, in words that fit the kind', () => {
        const labels = (by: string, locale: 'en' | 'fr' = 'en') =>
            directionsOf(
                sort.choices.find((choice) => choice.by === by)!,
                translator(locale),
            ).map(({ label }) => label);

        expect(labels('created')).toEqual(['Newest', 'Oldest']);
        expect(labels('title')).toEqual(['A to Z', 'Z to A']);
        expect(labels('year')).toEqual(['0 to 9', '9 to 0']);
        expect(labels('read')).toEqual(['Yes', 'No']);
        expect(labels('created', 'fr')).toEqual(['Récent', 'Ancien']);
        expect(labels('title', 'fr')).toEqual(['A à Z', 'Z à A']);
    });
});

describe('everyOrder', () => {
    it('gives every choice in both directions', () => {
        expect(everyOrder(sort, translator('en')).map(({ label }) => label)).toEqual([
            'Date added, newest',
            'Date added, oldest',
            'Title, A to Z',
            'Title, Z to A',
            'Name, A to Z',
            'Name, Z to A',
            'Year, 0 to 9',
            'Year, 9 to 0',
            'Read, yes',
            'Read, no',
        ]);
        expect(everyOrder(sort, translator('fr'))[0]).toEqual({
            value: 'created:desc',
            label: 'Date d’ajout, récent',
            order: { by: 'created', direction: 'desc' },
        });
    });
});

describe('orderBy', () => {
    it('starts another choice in its usual direction', () => {
        expect(orderBy(sort.choices, 'year')).toEqual({ by: 'year', direction: 'asc' });
        expect(orderBy(sort.choices, 'read')).toEqual({ by: 'read', direction: 'desc' });
        expect(orderBy(sort.choices, 'gone')).toBeUndefined();
    });
});

describe('rememberOrder', () => {
    afterEach(() => vi.unstubAllGlobals());

    it('saves the orders one after the other, even after one that failed', async () => {
        const answers: ((failed?: Error) => void)[] = [];
        const send = vi.fn(
            (_path: string, _request: RequestInit) =>
                new Promise((resolve, reject) => {
                    answers.push((failed) => (failed ? reject(failed) : resolve({ ok: true })));
                }),
        );
        vi.stubGlobal('fetch', send);
        vi.stubGlobal('document', { cookie: 'other=1; XSRF-TOKEN=a%3Db' });

        rememberOrder({ item_type_id: 'books' }, { by: 'year', direction: 'asc' });
        rememberOrder({ item_type_id: 'books' }, { by: 'year', direction: 'desc' });
        await vi.waitFor(() => expect(send).toHaveBeenCalledTimes(1));
        answers[0](new Error('offline'));
        await vi.waitFor(() => expect(send).toHaveBeenCalledTimes(2));

        const [path, request] = send.mock.calls[1];
        expect(path).toBe('/sort-order');
        expect(request).toMatchObject({ method: 'PUT', headers: { 'X-XSRF-TOKEN': 'a=b' } });
        expect(JSON.parse(request.body as string)).toEqual({ item_type_id: 'books', sort: 'year', direction: 'desc' });
    });
});
