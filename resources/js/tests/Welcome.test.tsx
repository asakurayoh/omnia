import { renderToStaticMarkup } from 'react-dom/server';
import { expect, test, vi } from 'vite-plus/test';
import Welcome from '../pages/Welcome';

const page = vi.hoisted(() => ({ props: {} }));

vi.mock('@inertiajs/react', async (original) => ({ ...(await original<object>()), usePage: () => page }));

test.each([
    ['en', 'Manage your collection of everything'],
    ['fr', 'Toutes tes collections, au même endroit'],
])('the welcome page presents Omnia (%s)', (locale, tagline) => {
    page.props = { locale };
    const html = renderToStaticMarkup(<Welcome />);

    expect(html).toContain('Omnia');
    expect(html).toContain(tagline);
});

test('the content of a page without the menu can take the focus', () => {
    page.props = { locale: 'en' };

    expect(renderToStaticMarkup(<Welcome />)).toMatch(/<main[^>]* tabindex="-1"/i);
});
