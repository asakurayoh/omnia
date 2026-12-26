import { beforeEach, describe, expect, it, vi } from 'vite-plus/test';

import { forgetListsOnArrival, rememberedList, rememberList, wayBack } from '@/lib/way-back';

const all = { href: '/', label: 'All' };
const books = { href: '/collection/books', label: 'Books' };
const back = (address: string) => wayBack([all, books], address);

describe('wayBack', () => {
    it.each([
        ['/?entity=frank&sort=title&page=2', all],
        ['/collection/books?filters%5Byear%5D=1965&view=unread&page=3', books],
    ])('leads back to %s, under the name of its list', (address, list) => {
        expect(back(address)).toEqual({ ...list, href: address });
    });

    it.each([
        '',
        '/settings',
        '/collection/records',
        '/items/01j',
        '//evil.example/',
        '/\\evil.example/',
        'https://evil.example/collection/books',
        'javascript:alert(1)',
    ])('leads to the last list without one, as from “%s”', (address) => {
        expect(back(address)).toEqual(books);
    });
});

describe('wayBack to a single list', () => {
    const authors = { href: '/entities/authors', label: 'Authors' };

    it('keeps the address of that list', () => {
        const address = '/entities/authors?filters%5Bnationality%5D=French&sort=title&direction=desc&page=2';

        expect(wayBack([authors], address)).toEqual({ ...authors, href: address });
    });

    it.each(['', '/items/01j', '/entities/countries/01j', '/entities/authors/01j', '//evil.example/entities/authors'])(
        'leads to its start from “%s”',
        (address) => {
            expect(wayBack([authors], address)).toEqual(authors);
        },
    );
});

describe('the list that the tab keeps', () => {
    const list = '/collection/books?page=3';
    const arrive = (type: string, referrer = '') => {
        vi.stubGlobal('document', { referrer });
        Object.assign(window, { performance: { getEntriesByType: () => [{ type }] } });
        forgetListsOnArrival();
    };

    beforeEach(() => {
        const storage: Record<string, unknown> = {};
        Object.defineProperties(storage, {
            getItem: { value: (key: string) => storage[key] ?? null },
            setItem: { value: (key: string, value: string) => (storage[key] = value) },
            removeItem: { value: (key: string) => delete storage[key] },
        });
        vi.stubGlobal('window', { sessionStorage: storage, location: { origin: 'https://omnia.test' } });
        vi.stubGlobal('document', { referrer: '' });

        return () => vi.unstubAllGlobals();
    });

    it('is that of each item, and outlives a reload', () => {
        rememberList('/items/dune', list);
        arrive('reload');

        expect(rememberedList('/items/dune')).toBe(list);
        expect(rememberedList('/items/foundation')).toBe('');
    });

    it('is forgotten when an address is opened directly, and nothing else is', () => {
        rememberList('/items/dune', list);
        window.sessionStorage.setItem('other', 'kept');
        arrive('navigate');

        expect(rememberedList('/items/dune')).toBe('');
        expect(window.sessionStorage.getItem('other')).toBe('kept');
    });

    it('is the page whose link opened a new tab, unless it is another site', () => {
        arrive('navigate', `https://omnia.test${list}`);
        expect(rememberedList('/items/dune')).toBe(list);

        arrive('navigate', `https://omnia.test.evil.example${list}`);
        expect(rememberedList('/items/dune')).toBe('');
    });
});
