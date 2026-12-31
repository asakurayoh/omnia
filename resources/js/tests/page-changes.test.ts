// @vitest-environment jsdom
import { afterAll, afterEach, beforeAll, beforeEach, expect, test, vi } from 'vite-plus/test';
import { announcePageChanges } from '../lib/page-changes';

let stop: () => void;

function fire(event: 'navigate' | 'success', url: string, component = 'Books/Index') {
    document.dispatchEvent(new CustomEvent(`inertia:${event}`, { detail: { page: { url, component, props: {} } } }));
}

/** What Inertia does for a visit: it swaps the content, fires its events, then updates the title. */
function visit(url: string, title: string, { component = 'Books/Index', content = '<a href="#next">Next</a>' } = {}) {
    document.querySelector('main')!.innerHTML = content;
    fire('navigate', url, component);
    fire('success', url, component);
    setTimeout(() => (document.title = title), 1);
    vi.runAllTimers();
}

function announced() {
    return document.querySelector('[aria-live]')?.textContent;
}

beforeAll(() => {
    vi.useFakeTimers();
});

beforeEach(() => {
    document.title = 'Books · Omnia';
    document.body.innerHTML = '<a id="menu" href="#menu">Menu</a><main tabindex="-1"></main>';
    stop = announcePageChanges();
    fire('navigate', '/home/books');
    vi.runAllTimers();
    document.getElementById('menu')!.focus();
});

afterEach(() => stop());
afterAll(() => {
    vi.useRealTimers();
});

test('the first load is left to the browser', () => {
    expect(announced()).toBe('');
    expect(document.activeElement?.id).toBe('menu');
});

test('a new page is announced and takes the focus, without scrolling', () => {
    const focus = vi.spyOn(document.querySelector('main')!, 'focus');
    visit('/home/authors', 'Authors · Omnia', { component: 'Authors/Index' });

    expect(announced()).toBe('Authors · Omnia');
    expect(document.activeElement?.tagName).toBe('MAIN');
    expect(focus).toHaveBeenCalledExactlyOnceWith({ preventScroll: true });
});

test('another address of the same component is a new page', () => {
    visit('/home/books/2', 'Dune · Omnia');

    expect(announced()).toBe('Dune · Omnia');
    expect(document.activeElement?.tagName).toBe('MAIN');
});

test('the Back button, which only navigates, is announced too', () => {
    visit('/home/authors', 'Authors · Omnia', { component: 'Authors/Index' });
    document.getElementById('menu')!.focus();
    document.title = 'Books · Omnia';
    fire('navigate', '/home/books');
    vi.runAllTimers();

    expect(announced()).toBe('Books · Omnia');
    expect(document.activeElement?.tagName).toBe('MAIN');
});

test('an error page at the same address, which only succeeds, is announced', () => {
    document.title = 'Something went wrong. · Omnia';
    fire('success', '/home/books', 'Error');
    vi.runAllTimers();

    expect(announced()).toBe('Something went wrong. · Omnia');
    expect(document.activeElement?.tagName).toBe('MAIN');
});

test.each(['/home/books?status=read', '/home/books#dune', '/home/books'])(
    'the same page with other data stays silent (%s)',
    (url) => {
        visit(url, 'Books · Omnia');

        expect(announced()).toBe('');
        expect(document.activeElement?.id).toBe('menu');
    },
);

test('a field of the new page that already has the focus keeps it', () => {
    document.querySelector('main')!.innerHTML = '<input />';
    document.querySelector('input')!.focus();
    fire('navigate', '/login', 'Login');
    vi.runAllTimers();

    expect(document.activeElement?.tagName).toBe('INPUT');
    expect(announced()).toBe('Books · Omnia');
});

test('a button that stays from the last page loses the focus', () => {
    document.querySelector('main')!.innerHTML = '<button>Save and continue</button>';
    document.querySelector('button')!.focus();
    document.dispatchEvent(new CustomEvent('inertia:start', { detail: { visit: {} } }));
    fire('navigate', '/home/books/2');
    vi.runAllTimers();

    expect(document.activeElement?.tagName).toBe('MAIN');
});

test('a field of the new page keeps the focus while the page loads the rest of its data', () => {
    document.querySelector('main')!.innerHTML = '<input />';
    document.querySelector('input')!.focus();
    document.dispatchEvent(new CustomEvent('inertia:start', { detail: { visit: { async: true } } }));
    fire('navigate', '/login', 'Login');
    vi.runAllTimers();

    expect(document.activeElement?.tagName).toBe('INPUT');
});
