import { describe, expect, it } from 'vite-plus/test';

import { addressText, domainOf, isWebAddress, openableUrl, typedUrl } from '@/lib/web-address';

import cases from '../../../tests/fixtures/web-addresses.json';

describe('typedUrl', () => {
    it.each(cases)('reads $typed as the server does', ({ typed, stored, domain }) => {
        const url = typedUrl(typed);

        expect(url?.href.replace(/\/$/, '')).toBe(stored?.replace(/\/$/, ''));
        expect(url ? domainOf(url) : undefined).toBe(domain);
    });
});

describe('openableUrl', () => {
    it.each(cases.filter(({ stored }) => stored !== null))('opens $stored once stored', ({ stored }) => {
        expect(openableUrl(stored ?? '')?.href.replace(/\/$/, '')).toBe(stored?.replace(/\/$/, ''));
    });

    it('opens nothing else, not even a domain alone, which would lead inside the application', () => {
        for (const { typed } of cases.filter(({ stored }) => stored === null)) {
            expect(openableUrl(typed)).toBeNull();
        }
        expect(openableUrl('example.com')).toBeNull();
        expect(openableUrl('')).toBeNull();
    });
});

describe('isWebAddress', () => {
    it('knows an address from the other values, and from a shape that the server never stores', () => {
        expect(isWebAddress({ url: 'https://example.com' })).toBe(true);
        expect(isWebAddress({ url: 'https://example.com', text: 'Dune' })).toBe(true);
        for (const value of [null, 'https://example.com', ['keanu'], { url: 1 }, { url: '', text: {} }]) {
            expect(isWebAddress(value)).toBe(false);
        }
    });
});

describe('addressText', () => {
    it('shows the text and the address, so that neither hides the other', () => {
        expect(addressText({ url: 'https://example.com' })).toBe('https://example.com');
        expect(addressText({ url: 'https://example.com', text: 'The book’s page' })).toBe(
            'The book’s page (https://example.com)',
        );
    });
});
