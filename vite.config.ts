import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

// Set by DDEV: Vite listens inside the web container while browsers reach it on port 5173 of the project's URL.
const vitePort = 5173;
const appUrl = process.env.DDEV_PRIMARY_URL;
const publicUrl = appUrl ? new URL(appUrl) : undefined;
if (publicUrl) {
    publicUrl.port = String(vitePort);
}

export default defineConfig(({ isSsrBuild }) => ({
    lint: {
        ignorePatterns: [
            'public/**',
            'bootstrap/ssr/**',
            'storage/**',
            'target/**',
            '.agents/**',
            '.claude/**',
            '.worktrees/**',
            '.evidence/**',
        ],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        // Installed agent skills are vendored; reformatting them would break skills-lock.json hashes.
        ignorePatterns: [
            '**/*.md',
            'resources/views/**',
            '.agents/**',
            '.claude/**',
            '.worktrees/**',
            '.evidence/**',
            'skills-lock.json',
            // One group a line, as `docs/item-types.md` exports it.
            'resources/isbn-ranges.json',
        ],
    },
    test: {
        include: ['resources/js/**/*.test.{ts,tsx}'],
    },
    plugins: lazyPlugins(() => [
        laravel({
            input: 'resources/js/app.tsx',
            refresh: ['resources/views/**'],
            detectTls: false,
        }),
        inertia(),
        react(),
        tailwindcss(),
    ]),
    ssr: isSsrBuild ? { noExternal: true } : undefined,
    server: {
        host: publicUrl ? '0.0.0.0' : 'localhost',
        port: vitePort,
        strictPort: true,
        origin: publicUrl?.origin,
        // Setting origin makes laravel-vite-plugin allow only Vite's own origin; pages load from the app's.
        cors: publicUrl && { origin: appUrl },
        hmr: publicUrl && { host: publicUrl.hostname, protocol: 'wss', clientPort: vitePort },
        watch: { ignored: ['**/storage/**', '**/target/**', '**/.worktrees/**', '**/.evidence/**'] },
    },
}));
