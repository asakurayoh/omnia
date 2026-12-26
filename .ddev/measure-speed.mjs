// Measures how long the pages and the saves of a large collection take (see docs/items.md#measuring-the-speed). It
// fills a database of its own, `speed`, with 100,000 items and 20,000 entities, serves it with the release build, and
// prints the median time of each request. Nothing of the checkout's own database or images changes.
// Usage, from the checkout: ddev exec node .ddev/measure-speed.mjs [requests of each, 21 by default]

import { execFileSync, spawn } from 'node:child_process';
import { cpSync, mkdirSync, mkdtempSync, rmSync, symlinkSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

const ROUNDS = Number(process.argv[2] ?? 21);
const SERVER = 'postgres://db:db@db:5432';
const PORT = 8123;
const URL_BASE = `http://127.0.0.1:${PORT}`;

// Ids are ULIDs in lower case, whose alphabet holds every hexadecimal digit. The demo data gives the types, and user 1.
const id = (prefix, number) => `'01' || substr(md5('${prefix}' || ${number}), 1, 24)`;
const property = (table, owner, type, slug) =>
    `(SELECT id FROM ${table} WHERE slug = '${slug}' AND ${owner} = (SELECT id FROM ${type}))`;
const author = (slug) => property('entity_type_properties', 'entity_type_id', 'authors', slug);
const book = (slug) => property('item_type_properties', 'item_type_id', 'books', slug);
const FILL = `
    CREATE TEMP VIEW authors AS SELECT id FROM entity_types WHERE slug = 'authors';
    CREATE TEMP VIEW books AS SELECT id FROM item_types WHERE slug = 'books';
    INSERT INTO users (name, email, created_at, updated_at) VALUES ('Other', 'other@example.com', now(), now());
    INSERT INTO entities (id, entity_type_id, "values", title, sort_title, created_at, updated_at)
    SELECT ${id('entity', 'n')}, (SELECT id FROM authors),
           jsonb_build_object(${author('name')}, name, ${author('birth-year')}, 1900 + n % 100), name, name, now(), now()
    FROM (SELECT n, CASE n WHEN 12345 THEN 'Zoltan Quixley' ELSE 'Author ' || md5(n::text) END AS name
          FROM generate_series(1, 20000) AS n) AS named;
    INSERT INTO items (id, user_id, item_type_id, "values", title, sort_title, created_at, updated_at)
    SELECT ${id('item', 'n')}, CASE WHEN n % 10 = 0 THEN (SELECT max(id) FROM users) ELSE 1 END, (SELECT id FROM books),
           jsonb_build_object(
               ${book('title')}, title,
               ${book('year')}, 1900 + n % 120,
               ${book('author')}, jsonb_build_array(${id('entity', '(n % 20000 + 1)')})
           ),
           title, title || E'\\t' || 'Author ' || md5((n % 20000 + 1)::text) || ' (' || 1900 + n % 120 || ')',
           now() - n * interval '1 minute', now()
    FROM (SELECT n, CASE n WHEN 54321 THEN 'Zanzibar Nights' ELSE 'Book ' || md5(n::text) END AS title
          FROM generate_series(1, 100000) AS n) AS titled;
    VACUUM ANALYZE;`;

const psql = (database, sql) =>
    execFileSync('psql', [`${SERVER}/${database}`, '-v', 'ON_ERROR_STOP=1', '-qAt'], { input: sql })
        .toString()
        .trim();

/** One request, with the cookies of the ones before; the body is read, as a browser does. */
const cookies = new Map();
async function send(method, path, data) {
    const response = await fetch(URL_BASE + path, {
        method,
        redirect: 'manual',
        headers: {
            cookie: [...cookies].map(([name, value]) => `${name}=${value}`).join('; '),
            'x-xsrf-token': decodeURIComponent(cookies.get('XSRF-TOKEN') ?? ''),
            'content-type': 'application/json',
        },
        body: data && JSON.stringify(data),
    });
    const text = await response.text();
    for (const cookie of response.headers.getSetCookie()) {
        const [, name, value] = cookie.match(/^([^=]+)=([^;]*)/);
        cookies.set(name, value);
    }
    // A save redirects; so does a page that refuses the visitor, which must not count.
    if (!(method === 'GET' ? [200] : [302, 303]).includes(response.status)) {
        throw new Error(
            `${method} ${path} answered ${response.status} ${response.headers.get('location') ?? text.slice(0, 500)}`,
        );
    }
}

/** Print the times of a request. The first one, which fills the caches, doesn't count. */
async function measure(label, request) {
    const times = [];
    for (let round = 0; round <= ROUNDS; round++) {
        const start = performance.now();
        await request(round);
        times.push(performance.now() - start);
    }
    const sorted = times.slice(1).sort((a, b) => a - b);
    const [median, slowest] = [sorted[Math.floor(ROUNDS / 2)], sorted[ROUNDS - 1]];
    console.log(`| ${label} | ${median.toFixed(1)} ms | ${slowest.toFixed(1)} ms |`);
}

const work = mkdtempSync(join(tmpdir(), 'omnia-speed-'));
const binary = resolve('target/release/omnia');
let app;
try {
    execFileSync('cargo', ['build', '--release'], { stdio: 'inherit' });

    // The server writes the images of the demo data in its folder: it gets one of its own.
    cpSync('.env', join(work, '.env'));
    for (const folder of ['public', 'resources']) {
        symlinkSync(resolve(folder), join(work, folder));
    }
    mkdirSync(join(work, 'storage'));
    const options = {
        cwd: work,
        stdio: ['ignore', 'ignore', 'inherit'],
        env: {
            ...process.env,
            APP_ENV: 'local',
            APP_URL: URL_BASE,
            DATABASE_URL: `${SERVER}/speed`,
            SERVER_HOST: '127.0.0.1',
            SERVER_PORT: String(PORT),
            LOG_LEVEL: 'error',
        },
    };
    psql('db', 'DROP DATABASE IF EXISTS speed WITH (FORCE)');
    psql('db', 'CREATE DATABASE speed');
    execFileSync(binary, ['migrate', '--seed', '--force'], options);
    psql('speed', FILL);

    app = spawn(binary, [], options);
    for (let attempt = 0; ; attempt++) {
        try {
            await send('GET', '/login');
            break;
        } catch (error) {
            if (attempt === 50) {
                throw error;
            }
            await new Promise((done) => setTimeout(done, 200));
        }
    }
    await send('POST', '/_dev/sessions', { user: 1 });

    const [type, title, name, entity] = psql(
        'speed',
        `CREATE TEMP VIEW authors AS SELECT id FROM entity_types WHERE slug = 'authors';
         CREATE TEMP VIEW books AS SELECT id FROM item_types WHERE slug = 'books';
         SELECT (SELECT id FROM books), ${book('title')}, ${author('name')}, ${id('entity', '7')}`,
    ).split('|');
    const pages = {
        'The collection': '/',
        'The items of a type': '/collection/books',
        'The items of a type, by title': '/collection/books?sort=title',
        'The items of a type, by title from Z': '/collection/books?sort=title&direction=desc',
        'The items of a type, by year': '/collection/books?sort=year',
        // The slowest order: the sort title of the entity of each item.
        'The items of a type, by publisher': '/collection/books?sort=publisher',
        'The items of an entity': `/?entity=${entity}`,
        'A search for a text found in one item': '/collection/books?filters[title]=zanzibar',
        // The slowest search: no index for one letter, and every title is compared to its end.
        'A search for one letter, found in two items': '/collection/books?filters[title]=z',
        'The items of a type without a publisher': '/collection/books?filters[publisher][is]=empty',
        'The statistics of every item': '/statistics',
        'The statistics of a type': '/statistics/books',
        'The entities of a type, with their counts': '/entities/authors',
        'A search for an entity in a form': '/entities/authors/options?search=quixley',
        'The item types': '/item-types',
        'The entity types': '/entity-types',
    };

    console.log(`| Request | Median of ${ROUNDS} | Slowest |\n| --- | --- | --- |`);
    for (const [label, path] of Object.entries(pages)) {
        await measure(label, () => send('GET', path));
    }
    await measure('Adding an item', (round) =>
        send('POST', '/items', { item_type_id: type, values: { [title]: `New ${round}` } }),
    );
    await measure('Renaming an entity', (round) =>
        send('PUT', `/entities/${entity}`, { values: { [name]: `Renamed ${round}` } }),
    );

    // A refused save redirects too: make sure that these were saved.
    const saved = psql(
        'speed',
        `SELECT (SELECT COUNT(*) FROM items WHERE "values" ->> '${title}' LIKE 'New %'),
                (SELECT title FROM entities WHERE id = '${entity}')`,
    );
    if (saved !== `${ROUNDS + 1}|Renamed ${ROUNDS}`) {
        throw new Error(`The saves were refused: ${saved}`);
    }
} finally {
    app?.kill();
    rmSync(work, { recursive: true, force: true });
    psql('db', 'DROP DATABASE IF EXISTS speed WITH (FORCE)');
}
