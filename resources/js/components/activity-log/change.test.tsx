import { renderToStaticMarkup } from 'react-dom/server';
import { expect, it, vi } from 'vite-plus/test';

import { Change } from '@/components/activity-log/change';

vi.mock('@inertiajs/react', () => ({ usePage: () => ({ props: { locale: 'en' } }) }));

const html = (change: Parameters<typeof Change>[0]) =>
    renderToStaticMarkup(<Change {...change} />).replace(/ class="(?!sr-only)[^"]*"/g, '');

it('says to screen readers what was removed and added, with an arrow only between two whole values', () => {
    const removed = { type: 'removed', text: '1956' } as const;
    const added = { type: 'added', text: '1965' } as const;
    const del = '<del><span class="sr-only">removed: </span><span>1956</span></del>';
    const ins = '<ins><span class="sr-only">added: </span><span>1965</span></ins>';

    expect(html({ parts: [removed, added] })).toBe(`<span>${del}<span aria-hidden="true"> → </span>${ins}</span>`);
    expect(html({ parts: [{ type: 'same', text: 'In ' }, removed, { type: 'same', text: ' ' }, added] })).toBe(
        `<span>In ${del} ${ins}</span>`,
    );
});

it('leaves the empty lines between the paragraphs uncolored', () => {
    expect(html({ parts: [{ type: 'added', text: 'One\n\nTwo' }] })).toBe(
        '<span><ins><span class="sr-only">added: </span><span>One</span>\n\n<span>Two</span></ins></span>',
    );
});
