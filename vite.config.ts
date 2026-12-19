import inertia from '@inertiajs/vite';
import tailwindcss from '@tailwindcss/vite';
import react from '@vitejs/plugin-react';
import laravel from 'laravel-vite-plugin';
import { defineConfig, lazyPlugins } from 'vite-plus';

// Set by bin/dev: Vite listens inside its container while browsers reach it through Traefik at this URL.
const publicUrl = process.env.OMNIA_VITE_URL ? new URL(process.env.OMNIA_VITE_URL) : undefined;

export default defineConfig(({ isSsrBuild }) => ({
    lint: {
        ignorePatterns: ['public/**', 'bootstrap/ssr/**', 'storage/**', 'target/**', '.agents/**', '.claude/**'],
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        // Installed agent skills are vendored; reformatting them would break skills-lock.json hashes.
        ignorePatterns: ['**/*.md', 'resources/views/**', '.agents/**', '.claude/**', 'skills-lock.json'],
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
        origin: publicUrl?.origin,
        // Setting origin makes laravel-vite-plugin allow only Vite's own origin; pages load from the app's.
        cors: publicUrl && { origin: process.env.APP_URL },
        hmr: publicUrl && { host: publicUrl.hostname, clientPort: Number(publicUrl.port || 80) },
        watch: { ignored: ['**/storage/**', '**/target/**'] },
    },
}));
