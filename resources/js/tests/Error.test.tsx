import { renderToStaticMarkup } from 'react-dom/server';
import { expect, test } from 'vite-plus/test';
import ErrorPage from '../pages/Error';

test('the error page shows the status and the message', () => {
    const html = renderToStaticMarkup(<ErrorPage error={{ status: 404, message: 'Not Found' }} />);

    expect(html).toContain('404');
    expect(html).toContain('Not Found');
});
