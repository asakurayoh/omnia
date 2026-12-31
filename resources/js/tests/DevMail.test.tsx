import { renderToStaticMarkup } from 'react-dom/server';
import { expect, test, vi } from 'vite-plus/test';
import DevMail from '../pages/Dev/Mail';

// Outside an Inertia application, Head has no document to write to.
vi.mock('@inertiajs/react', async (original) => ({ ...(await original<object>()), Head: () => null }));

const props = {
    previews: [
        { key: 'test-email', name: 'Test Email' },
        { key: 'invitation', name: 'Invitation' },
    ],
    selected: { email: 'test-email', locale: 'fr', format: 'html', width: 'phone' },
    email: { subject: 'Bonjour', html: '<p>Bonjour en HTML</p>', text: 'Bonjour en texte' },
} as const;

function render(overrides = {}) {
    return renderToStaticMarkup(<DevMail {...props} {...overrides} />);
}

test('a link changes one choice and keeps the others', () => {
    const html = render().replaceAll('&amp;', '&');

    expect(html).toContain('/_dev/mail?email=invitation&locale=fr&format=html&width=phone');
    expect(html).toContain('/_dev/mail?email=test-email&locale=en&format=html&width=phone');
});

test('the HTML version stays in a sandboxed frame', () => {
    const html = render();

    expect(html).toContain('sandbox=""');
    expect(html).toContain('&lt;p&gt;Bonjour en HTML&lt;/p&gt;');
    expect(html).not.toContain('Bonjour en texte');
});

test('the text version replaces the frame', () => {
    const html = render({ selected: { ...props.selected, format: 'text' } });

    expect(html).toContain('Bonjour en texte');
    expect(html).not.toContain('<iframe');
});

test('the phone width narrows the email', () => {
    expect(render()).toContain('max-w-[375px]');
    expect(render({ selected: { ...props.selected, width: 'desktop' } })).not.toContain('max-w-[375px]');
});

test('the current choices are marked', () => {
    const current = [...render().matchAll(/<a[^>]*aria-current="true"[^>]*>([^<]*)</g)].map(([, name]) => name);

    expect(current).toEqual(['Test Email', 'French', 'HTML', 'Phone']);
});

test('the subject and the text version declare their language', () => {
    const html = render({ selected: { ...props.selected, format: 'text' } });

    expect(html).toContain('<span lang="fr">Bonjour</span>');
    expect(html).toMatch(/<pre lang="fr"[^>]*>Bonjour en texte/);
});

test('the page says when a version is missing', () => {
    expect(render({ email: { ...props.email, html: null } })).toContain('This email has no HTML version.');
});
