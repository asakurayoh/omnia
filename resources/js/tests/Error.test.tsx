import { renderToStaticMarkup } from 'react-dom/server';
import { expect, test, vi } from 'vite-plus/test';
import ErrorPage from '../pages/Error';

const page = vi.hoisted(() => ({ props: {} }));

// Outside an Inertia application, Head has no document to write to.
vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<object>()),
    Head: () => null,
    usePage: () => page,
}));

function render(status: number, props = {}) {
    page.props = props;

    return renderToStaticMarkup(<ErrorPage error={{ status }} />);
}

test.each([
    [403, 'Tu n&#x27;as pas accès à cette page.'],
    [404, 'Cette page n&#x27;existe pas.'],
    [419, 'Cette page a expiré. Recharge-la, puis réessaie.'],
    [429, 'Trop de demandes. Attends un moment, puis réessaie.'],
    [500, 'Un problème est survenu.'],
    [503, 'Omnia est en maintenance. Reviens bientôt.'],
    [418, 'Un problème est survenu.'],
])('error %i is explained in French', (status, message) => {
    const html = render(status, { locale: 'fr' });

    expect(html).toContain(String(status));
    expect(html).toContain(message);
});

test('an error page without the shared props is in English', () => {
    expect(render(404)).toContain('This page doesn&#x27;t exist.');
});

test('an error page leads to the home page', () => {
    expect(render(404)).toMatch(/<a[^>]*href="\/"[^>]*>Go to the home page</);
});
