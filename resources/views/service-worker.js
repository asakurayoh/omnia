// Keeps one page, the one that says there is no connection, and shows it only when opening a page can't reach the
// server. It handles and stores nothing else (see docs/deployment.md). src/offline.rs fills in the two constants.
const PAGE = '__PATH__';
const CACHE = 'offline-__VERSION__';

self.addEventListener('install', (event) => {
    self.skipWaiting();
    event.waitUntil(caches.open(CACHE).then((cache) => cache.add(new Request(PAGE, { cache: 'reload' }))));
});

self.addEventListener('activate', (event) => {
    const replaced = caches
        .keys()
        .then((names) => Promise.all(names.filter((name) => name !== CACHE).map((name) => caches.delete(name))));
    event.waitUntil(Promise.all([replaced, self.clients.claim()]));
});

self.addEventListener('fetch', (event) => {
    if (event.request.mode !== 'navigate' || event.request.method !== 'GET') return;

    event.respondWith(
        fetch(event.request).catch(async (error) => {
            const cache = await caches.open(CACHE);
            const page = await cache.match(PAGE, { ignoreVary: true });
            if (!page) throw error;

            return page;
        }),
    );
});
