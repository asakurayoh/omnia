// Saves a signed-in browser session to .evidence/auth.json, for `evidence-kit ui record --storage-state` (see
// docs/pull-request-evidence.md). It signs in through the dev toolbar's "Sign in as", so it needs a local app.
// Usage, from the checkout: node .ddev/evidence-sign-in.mjs <app url> [user id, the first user by default]

import { mkdirSync } from 'node:fs';
import { chromium } from 'playwright';

const [url, user = '1'] = process.argv.slice(2);
if (!url) {
    console.error('Usage: node .ddev/evidence-sign-in.mjs <app url> [user id]');
    process.exit(1);
}

const browser = await chromium.launch();
try {
    const context = await browser.newContext({ ignoreHTTPSErrors: true });
    const page = await context.newPage();
    await page.goto(new URL('/login', url).href);

    const xsrf = (await context.cookies()).find((cookie) => cookie.name === 'XSRF-TOKEN');
    await page.request.post(new URL('/_dev/sessions', url).href, {
        data: { user: Number(user) },
        headers: { 'X-XSRF-TOKEN': decodeURIComponent(xsrf?.value ?? '') },
    });

    await page.goto(url);
    if (new URL(page.url()).pathname === '/login') {
        throw new Error(`Could not sign in as user ${user}: is the dev toolbar on, and does the user exist?`);
    }

    mkdirSync('.evidence', { recursive: true });
    await context.storageState({ path: '.evidence/auth.json' });
    console.log(`Signed in as user ${user}: .evidence/auth.json`);
} finally {
    await browser.close();
}
