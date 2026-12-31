import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

// In DDEV, Vite listens inside the web container and browsers reach it on this port of the project's URL.
const port = 5173;
const appUrl = process.env.DDEV_PRIMARY_URL;
const ddev = appUrl ? { appUrl, hostname: new URL(appUrl).hostname } : undefined;

export default defineConfig(({ isSsrBuild }) => ({
    resolve: { alias: { '@': new URL('resources/js', import.meta.url).pathname } },
    lint: {
        ignorePatterns: ['public/**', 'bootstrap/ssr/**', 'storage/**', 'target/**', '.agents/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        ignorePatterns: ['**/*.md', 'resources/views/**', '.agents/**', 'skills-lock.json'],
    },
    test: {
        include: ['resources/js/**/*.test.{ts,tsx}'],
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: ['resources/js/app.tsx', 'resources/js/dev/toolbar.tsx'],
            refresh: ['resources/views/**'],
            detectTls: false,
        }),
        inertia(),
        react(),
        tailwindcss(),
    ]),
    ssr: isSsrBuild ? { noExternal: true } : undefined,
    server: {
        port,
        strictPort: true,
        host: ddev ? '0.0.0.0' : 'localhost',
        ...(ddev && {
            origin: `https://${ddev.hostname}:${port}`,
            cors: { origin: ddev.appUrl },
            hmr: { protocol: 'wss', host: ddev.hostname, clientPort: port },
        }),
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
}));
