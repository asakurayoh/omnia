import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it, vi } from 'vite-plus/test';

import { ShownValue } from '@/components/shown-value';
import type { CardValues } from '@/lib/item-header';

vi.mock('@inertiajs/react', () => ({ usePage: () => ({ props: { locale: 'en' } }) }));

const render = (value: CardValues[string]) => renderToStaticMarkup(createElement(ShownValue, { value }));
/** What a screen reader reads. */
const textOf = (html: string) => html.replace(/<[^>]*>/g, '');

describe('ShownValue', () => {
    it('shows a web address as a link that opens in a new tab, by its domain', () => {
        const html = render({ url: 'https://www.example.com/dune' });

        expect(html).toMatch(/^<a [^>]*href="https:\/\/www\.example\.com\/dune"/);
        expect(html).toContain('target="_blank"');
        expect(html).toContain('rel="noopener noreferrer"');
        expect(textOf(html)).toBe('example.com (opens in a new tab)');
    });

    it('describes a link whose text says something else by its real domain', () => {
        const html = render({ url: 'https://example.com', text: 'bank.example' });

        expect(html).toMatch(/^<a [^>]*href="https:\/\/example\.com\/"/);
        expect(html).toContain('rel="noopener noreferrer"');
        expect(html).toMatch(/aria-describedby="([^"]+)".*role="tooltip" id="\1"[^>]*>example\.com</);
        expect(textOf(html)).toContain('bank.example (opens in a new tab)');
    });

    it.each(['javascript:alert(1)', 'JAVASCRIPT:alert(1)', 'data:text/html,hello', '//example.com', 'example.com'])(
        'shows a stored %s as plain text, never as a link',
        (url) => {
            expect(render({ url })).toBe(url);
            expect(render({ url, text: 'Click me' })).toBe(`Click me (${url})`);
        },
    );
});
