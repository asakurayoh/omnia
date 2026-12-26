import { createElement, Fragment } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vite-plus/test';

import { type Action, actionOf } from '@/components/activity-log/action';
import { details, sentenceOf, tagOf } from '@/components/activity-log/activity-entry';
import { type Locale, translator } from '@/lib/i18n';
import type { ActivityEntry } from '@/types';

const t = translator('en');
const names = { itemTypes: new Map([['books', 'Books']]), entityTypes: new Map([['authors', 'Authors']]) };

const entry = (fields: Partial<ActivityEntry>): ActivityEntry => ({
    id: 1,
    log: 'items',
    event: 'updated',
    subject_type: 'item',
    changes: {},
    properties: {},
    causer_type: null,
    causer_id: null,
    created_at: '',
    ...fields,
});

/** The lines under an entry as text, “Label: [-old-]{+new+}”, then the notes. */
const lines = (activity: ActivityEntry) => {
    const { changes, notes } = details(activity, t, names);
    const marks = { same: ['', ''], removed: ['[-', '-]'], added: ['{+', '+}'] };

    return [
        ...changes.map(({ label, ...change }) =>
            'image' in change
                ? `${label}: ${change.image}`
                : 'gallery' in change
                  ? `${label}: +${change.gallery.added} -${change.gallery.removed}`
                  : `${label}: ${change.parts.map(({ type, text }) => marks[type].join(text)).join('')}`,
        ),
        ...notes,
    ];
};

/** The whole sentence of an entry: what is in bold between asterisks, then its tag between brackets. */
const sentence = (activity: ActivityEntry, locale: Locale, author = 'Ada') => {
    const translate = translator(locale);
    const markup = renderToStaticMarkup(createElement(Fragment, null, sentenceOf(activity, author, translate)));
    const tag = tagOf(activity, translate, names);

    return markup.replace(/<\/?strong[^>]*>/g, '*') + (tag ? ` [${tag}]` : '');
};

type Row = [name: string, action: Action, fields: Partial<ActivityEntry>, english: string, french: string];

const dune = { title: 'Dune', singular: 'Livre' };
const property = { name: 'Year', item_type_id: 'books' };
const rows: Row[] = [
    ...(['item', 'entity'] as const).flatMap((subject_type): Row[] => [
        [
            'added',
            'added',
            { subject_type, event: 'created', properties: dune },
            'Ada added *Dune* [Livre]',
            'Ada a ajouté *Dune* [Livre]',
        ],
        [
            'edited',
            'edited',
            { subject_type, event: 'updated', properties: dune },
            'Ada edited *Dune* [Livre]',
            'Ada a modifié *Dune* [Livre]',
        ],
        [
            'deleted',
            'deleted',
            { subject_type, event: 'deleted', properties: dune },
            'Ada deleted *Dune* [Livre]',
            'Ada a supprimé *Dune* [Livre]',
        ],
    ]),
    [
        'untitled',
        'edited',
        { properties: { title: null, singular: 'Livre' } },
        'Ada edited *Untitled livre* [Livre]',
        'Ada a modifié *Livre sans titre* [Livre]',
    ],
    [
        'item without a title',
        'edited',
        { properties: { singular: 'Livre' } },
        'Ada edited an item [Livre]',
        'Ada a modifié un item [Livre]',
    ],
    [
        'entity without a title',
        'edited',
        { subject_type: 'entity', properties: { singular: 'Auteur' } },
        'Ada edited an entity [Auteur]',
        'Ada a modifié une entité [Auteur]',
    ],
    [
        'item type',
        'added',
        { subject_type: 'item_type', event: 'created', properties: { name: 'Books' } },
        'Ada created *Books* [Item type]',
        'Ada a créé *Books* [Type d’item]',
    ],
    [
        'item type',
        'edited',
        { subject_type: 'item_type', event: 'updated', properties: { name: 'Books' } },
        'Ada edited *Books* [Item type]',
        'Ada a modifié *Books* [Type d’item]',
    ],
    [
        'entity type',
        'added',
        { subject_type: 'entity_type', event: 'created', properties: { name: 'Authors' } },
        'Ada created *Authors* [Entity type]',
        'Ada a créé *Authors* [Type d’entité]',
    ],
    [
        'entity type',
        'deleted',
        { subject_type: 'entity_type', event: 'deleted', properties: { name: 'Authors' } },
        'Ada deleted *Authors* [Entity type]',
        'Ada a supprimé *Authors* [Type d’entité]',
    ],
    [
        'property',
        'added',
        { subject_type: 'item_type_property', event: 'created', properties: property },
        'Ada added *Year* [Property of Books]',
        'Ada a ajouté *Year* [Propriété de Books]',
    ],
    [
        'property',
        'edited',
        {
            subject_type: 'entity_type_property',
            event: 'updated',
            properties: { name: 'City', entity_type_id: 'authors' },
        },
        'Ada edited *City* [Property of Authors]',
        'Ada a modifié *City* [Propriété de Authors]',
    ],
    [
        'property of a type that is gone',
        'deleted',
        { subject_type: 'item_type_property', event: 'deleted', properties: { name: 'Year', item_type_id: 'gone' } },
        'Ada deleted *Year* [Property]',
        'Ada a supprimé *Year* [Propriété]',
    ],
    [
        'shared property',
        'added',
        { log: 'item_types', subject_type: 'shared_property', event: 'created', properties: { name: 'Year' } },
        'Ada created *Year* [Shared property]',
        'Ada a créé *Year* [Propriété partagée]',
    ],
    [
        'shared property',
        'edited',
        { log: 'item_types', subject_type: 'shared_property', event: 'updated', properties: { name: 'Year' } },
        'Ada edited *Year* [Shared property]',
        'Ada a modifié *Year* [Propriété partagée]',
    ],
    [
        'shared property',
        'deleted',
        { log: 'item_types', subject_type: 'shared_property', event: 'deleted', properties: { name: 'Year' } },
        'Ada deleted *Year* [Shared property]',
        'Ada a supprimé *Year* [Propriété partagée]',
    ],
    [
        'end of a sharing',
        'other',
        { log: 'item_types', subject_type: 'shared_property', event: 'unshared', properties: { name: 'Year' } },
        'Ada stopped sharing *Year* [Shared property]',
        'Ada a cessé de partager *Year* [Propriété partagée]',
    ],
    [
        'shared property of a type',
        'added',
        { log: 'item_types', subject_type: 'item_type', event: 'shared_property_added', properties: property },
        'Ada added *Year* [Shared property of Books]',
        'Ada a ajouté *Year* [Propriété partagée de Books]',
    ],
    [
        'shared property of a type',
        'deleted',
        { log: 'item_types', subject_type: 'item_type', event: 'shared_property_removed', properties: property },
        'Ada removed *Year* [Shared property of Books]',
        'Ada a retiré *Year* [Propriété partagée de Books]',
    ],
    [
        'shared property of a type that is gone',
        'deleted',
        {
            log: 'item_types',
            subject_type: 'item_type',
            event: 'shared_property_removed',
            properties: { name: 'Year', item_type_id: 'gone' },
        },
        'Ada removed *Year* [Shared property]',
        'Ada a retiré *Year* [Propriété partagée]',
    ],
    [
        'merge',
        'other',
        {
            log: 'entities',
            subject_type: 'entity',
            event: 'merged',
            properties: {
                title: 'J.R.R. Tolkien',
                singular: 'Author',
                merged: { title: 'Tolkien, J. R. R.', singular: 'Author' },
            },
        },
        'Ada merged *J.R.R. Tolkien* with *Tolkien, J. R. R.* [Author]',
        'Ada a fusionné *J.R.R. Tolkien* avec *Tolkien, J. R. R.* [Author]',
    ],
    [
        'order of the item types',
        'other',
        { log: 'item_types', subject_type: null, event: 'reordered' },
        'Ada reordered the item types',
        'Ada a réordonné les types d’items',
    ],
    [
        'order of the entity types',
        'other',
        { log: 'entity_types', subject_type: null, event: 'reordered' },
        'Ada reordered the entity types',
        'Ada a réordonné les types d’entités',
    ],
    [
        'order of the properties',
        'other',
        { subject_type: 'item_type', event: 'properties_reordered', properties: { name: 'Books' } },
        'Ada reordered the properties of *Books*',
        'Ada a réordonné les propriétés de *Books*',
    ],
    [
        'order of the properties',
        'other',
        { subject_type: 'entity_type', event: 'properties_reordered', properties: { name: 'Authors' } },
        'Ada reordered the properties of *Authors*',
        'Ada a réordonné les propriétés de *Authors*',
    ],
    [
        'settings',
        'edited',
        { log: 'settings', subject_type: 'setting' },
        'Ada changed the *settings*',
        'Ada a modifié les *paramètres*',
    ],
    [
        'new user',
        'added',
        { log: 'users', subject_type: 'user', event: 'created', properties: { name: 'Bob' } },
        'Ada created *Bob* [User]',
        'Ada a créé *Bob* [Utilisateur]',
    ],
    [
        'user',
        'edited',
        { log: 'users', subject_type: 'user', properties: { name: 'Ada' } },
        'Ada edited their profile',
        'Ada a modifié son profil',
    ],
    [
        'sign-in with a code',
        'other',
        { log: 'security', subject_type: null, event: 'signed_in', properties: { method: 'code' } },
        'Ada signed in [With a code]',
        'Ada a ouvert une session [Avec un code]',
    ],
    [
        'sign-in with Google',
        'other',
        { log: 'security', subject_type: null, event: 'signed_in', properties: { method: 'google' } },
        'Ada signed in [With Google]',
        'Ada a ouvert une session [Avec Google]',
    ],
    [
        'sign-out',
        'other',
        { log: 'security', subject_type: null, event: 'signed_out' },
        'Ada signed out',
        'Ada a fermé sa session',
    ],
    [
        'email requested',
        'other',
        { log: 'security', subject_type: 'user', event: 'email_change_requested' },
        'Ada asked to change their email',
        'Ada a demandé à changer son courriel',
    ],
    [
        'email cancelled',
        'other',
        { log: 'security', subject_type: 'user', event: 'email_change_cancelled' },
        'Ada cancelled their email change',
        'Ada a annulé son changement de courriel',
    ],
    [
        'email confirmed',
        'other',
        { log: 'security', subject_type: 'user', event: 'email_change_confirmed' },
        'Ada confirmed their new email',
        'Ada a confirmé son nouveau courriel',
    ],
    [
        'email reverted',
        'other',
        { log: 'security', subject_type: 'user', event: 'email_change_reverted' },
        'Ada put their old email back',
        'Ada a remis son ancien courriel',
    ],
    [
        'email replaced',
        'other',
        { log: 'security', subject_type: 'user', event: 'email_replaced', properties: { name: 'Bob' } },
        'Ada changed the email of *Bob*',
        'Ada a changé le courriel de *Bob*',
    ],
    ['unknown event', 'other', { event: 'archived' }, 'Ada: items – archived', 'Ada\u00a0: items – archived'],
];

describe('sentenceOf and tagOf', () => {
    it.each(rows)('says who did what: %s, %s', (_, action, fields, english, french) => {
        const activity = entry(fields);

        expect(sentence(activity, 'en')).toBe(english);
        expect(sentence(activity, 'fr')).toBe(french);
        expect(actionOf(activity.event)).toBe(action);
    });
});

describe('details', () => {
    it('counts the items and the entities that a merge changed, but for none', () => {
        const merged = (items: number, entities: number) =>
            lines(
                entry({
                    subject_type: 'entity',
                    event: 'merged',
                    properties: { title: 'A', items_changed: items, entities_changed: entities },
                }),
            );

        expect(merged(2, 1)).toEqual(['2 items changed', '1 entity changed']);
        expect(merged(1, 0)).toEqual(['1 item changed']);
    });

    it('shows what an added item starts with, and nothing of a deleted one', () => {
        const values = { title: 'Dune', year: 1965, read: false, author: ['frank'] };
        const properties = {
            labels: { title: 'Title', author: 'Author', year: 'Year', notes: 'Notes', read: 'Read' },
            entities: { frank: { title: 'Frank Herbert', singular: 'Author' } },
        };

        expect(
            lines(
                entry({
                    event: 'created',
                    changes: { attributes: { values } },
                    properties: { ...properties, image: 'added' },
                }),
            ),
        ).toEqual(['Title: {+Dune+}', 'Author: {+Frank Herbert+}', 'Year: {+1965+}', 'Read: {+No+}', 'Image: added']);
        expect(lines(entry({ event: 'deleted', changes: { old: { values } }, properties }))).toEqual([]);
    });

    it('shows dates in words, and replaces them whole', () => {
        const changed = entry({
            changes: { old: { values: { first: '1965' } }, attributes: { values: { first: '1965-08-01' } } },
            properties: { labels: { first: 'First published' }, dates: ['first'] },
        });

        expect(lines(changed)).toEqual(['First published: [-1965-]{+August 1, 1965+}']);
    });

    it('marks what changed in each value of an item', () => {
        const changed = entry({
            changes: {
                old: {
                    values: { year: 1956, notes: 'To read again', summary: 'A planet of sand.', authors: ['a', 'b'] },
                },
                attributes: {
                    values: {
                        year: 1965,
                        publisher: 'Chilton Books',
                        summary: 'A world of sand.',
                        authors: ['b', 'a'],
                    },
                },
            },
            properties: {
                labels: {
                    year: 'Year',
                    publisher: 'Publisher',
                    notes: 'Notes',
                    summary: 'Summary',
                    authors: 'Authors',
                },
                entities: { a: { title: 'Terry' }, b: { title: 'Neil' } },
            },
        });

        expect(lines(changed)).toEqual([
            'Year: [-1956-]{+1965+}',
            'Publisher: {+Chilton Books+}',
            'Notes: [-To read again-]',
            'Summary: A [-planet-] {+world+} of sand.',
            'Authors: Neil, Terry (new order)',
        ]);
    });

    it('shows another picture of a user, and says that its visible area changed unless the image did', () => {
        const area = { x: 0, y: 0, size: 100 };
        const user = { log: 'users', subject_type: 'user' };

        expect(
            lines(
                entry({
                    ...user,
                    changes: {
                        old: { picture: 'icon', image_crop: null },
                        attributes: { picture: 'image', image_crop: area },
                    },
                    properties: { image: 'added' },
                }),
            ),
        ).toEqual(['Picture: [-Icon-]{+My image+}', 'Image: added']);
        expect(
            lines(
                entry({
                    ...user,
                    changes: { old: { image_crop: area }, attributes: { image_crop: { ...area, x: 10 } } },
                }),
            ),
        ).toEqual(['Visible area of the image changed']);
    });

    it('shows both addresses of an email change', () => {
        const confirmed = entry({
            log: 'security',
            subject_type: 'user',
            event: 'email_change_confirmed',
            properties: { old_email: 'ada@example.com', new_email: 'ada@example.org' },
        });

        expect(lines(confirmed)).toEqual([
            'Email: [-ada@example.com-]{+ada@example.org+}',
            'Signed out on every device',
        ]);
    });

    it('names the entities of an item as they were, without the lists that did not change', () => {
        const changed = entry({
            changes: {
                old: { values: { publisher: ['chilton'] } },
                attributes: { values: { publisher: ['chilton'], author: ['terry', 'nobody'] } },
            },
            properties: {
                labels: { author: 'Author', publisher: 'Publisher' },
                entities: {
                    terry: { title: 'Terry Pratchett', singular: 'Author' },
                    nobody: { title: null, singular: 'Author' },
                },
            },
        });

        expect(lines(changed)).toEqual(['Author: {+Terry Pratchett, Untitled author+}']);
    });

    it('shows the values associated with entities as a card does', () => {
        const changed = entry({
            changes: {
                old: { values: { actors: [{ entity: 'keanu' }] } },
                attributes: { values: { actors: [{ entity: 'keanu', value: 'neo' }] } },
            },
            properties: {
                labels: { actors: 'Actors' },
                link_values: { actors: { label: 'Role', kind: 'entity' } },
                entities: {
                    keanu: { title: 'Keanu Reeves', singular: 'Actor' },
                    neo: { title: 'Neo', singular: 'Character' },
                },
            },
        });

        expect(lines(changed)).toEqual(['Actors: [-Keanu Reeves-]{+Keanu Reeves (Neo)+}']);
    });

    it('says which value a property associates with each entity, and how many items lost theirs', () => {
        const role = { label: 'Role', kind: 'entity', entity_type_id: 'authors', required: true };
        const property = (fields: Partial<ActivityEntry>) =>
            entry({ log: 'item_types', subject_type: 'item_type_property', ...fields });

        expect(
            lines(
                property({
                    changes: { old: { link_value: role }, attributes: { link_value: null } },
                    properties: { name: 'Actors', values_deleted: 12 },
                }),
            ),
        ).toEqual(['Value of each entity: [-Role (Entity: Authors, Required)-]', 'Values deleted in 12 items']);
        expect(
            lines(
                property({
                    event: 'created',
                    changes: {
                        attributes: {
                            kind: 'entity',
                            entity_type_id: 'authors',
                            multiple: true,
                            link_value: { label: 'Rank', kind: 'number', entity_type_id: null, required: false },
                        },
                    },
                }),
            ),
        ).toEqual(['Entity type: Authors', 'Several values: Yes', 'Value of each entity: Rank (Number)']);
    });

    it('says what happened to the image of an item or an entity, whether or not its values changed', () => {
        expect(lines(entry({ properties: { image: 'replaced' } }))).toEqual(['Image: replaced']);
        expect(lines(entry({ event: 'created', properties: { image: 'added' } }))).toEqual(['Image: added']);
    });

    it('says whether an entity type allows an image, and how many were deleted', () => {
        const turnedOff = (images: number) =>
            entry({
                log: 'entity_types',
                subject_type: 'entity_type',
                changes: { old: { allows_image: true }, attributes: { allows_image: false } },
                properties: { name: 'Authors', images },
            });

        expect(lines(turnedOff(4))).toEqual(['Allow an image: [-Yes-]{+No+}', '4 images deleted']);
        expect(lines(turnedOff(1))).toEqual(['Allow an image: [-Yes-]{+No+}', '1 image deleted']);
    });

    it('gives the entity type and Several values of a property that links to entities', () => {
        const property = (fields: Partial<ActivityEntry>) =>
            entry({
                log: 'item_types',
                subject_type: 'item_type_property',
                properties: { item_type_id: 'books' },
                ...fields,
            });
        const attributes = { kind: 'entity', entity_type_id: 'authors', multiple: true };

        expect(lines(property({ event: 'created', changes: { attributes } }))).toEqual([
            'Entity type: Authors',
            'Several values: Yes',
        ]);
        expect(
            lines(
                property({
                    changes: { old: { entity_type_id: 'gone' }, attributes: { entity_type_id: 'authors' } },
                }),
            ),
        ).toEqual(['Entity type: [-a deleted type-]{+Authors+}']);
    });

    it('shows the rules of a property, and those of the value of each entity', () => {
        const changed = entry({
            log: 'item_types',
            subject_type: 'item_type_property',
            changes: {
                old: { rules: null, link_value: { label: 'Copies', kind: 'number' } },
                attributes: {
                    rules: { format: 'isbn' },
                    link_value: { label: 'Copies', kind: 'number', rules: { min: 1, max: 9 }, required: true },
                },
            },
        });

        expect(lines(changed)).toEqual([
            'Rules: {+ISBN+}',
            'Value of each entity: [-Copies (Number)-]{+Copies (Number, Minimum: 1, Maximum: 9, Required)+}',
        ]);
    });

    it('gives them for a property of an entity type too, apart from the type it belongs to', () => {
        const property = (fields: Partial<ActivityEntry>) =>
            entry({ log: 'entity_types', subject_type: 'entity_type_property', ...fields });
        const attributes = { kind: 'entity', linked_entity_type_id: 'authors', multiple: false };

        expect(lines(property({ event: 'created', changes: { attributes } }))).toEqual([
            'Entity type: Authors',
            'Several values: No',
        ]);
        expect(lines(property({ properties: { values_deleted: 2 } }))).toEqual(['Values deleted in 2 entities']);
    });

    it('names the entities that an entity links to, with only those that changed marked', () => {
        const changed = entry({
            log: 'entities',
            subject_type: 'entity',
            changes: {
                old: { values: { countries: ['fr', 'uk'] } },
                attributes: { values: { countries: ['fr', 'ca'] } },
            },
            properties: {
                labels: { countries: 'Countries' },
                entities: { fr: { title: 'France' }, uk: { title: 'United Kingdom' }, ca: { title: 'Canada' } },
            },
        });

        expect(lines(changed)).toEqual(['Countries: France, {+Canada+}, [-United Kingdom-]']);
    });

    it('shows a web address as plain text, after its own text', () => {
        const site = { url: 'https://example.com' };
        const properties = { labels: { site: 'Website' } };
        const attributes = { values: { site: { ...site, text: 'Publisher' } } };

        expect(lines(entry({ event: 'created', changes: { attributes }, properties }))).toEqual([
            'Website: {+Publisher (https://example.com)+}',
        ]);
        expect(lines(entry({ changes: { old: { values: { site } }, attributes }, properties }))).toEqual([
            'Website: [-https://example.com-]{+Publisher (https://example.com)+}',
        ]);
    });

    it('shows the default filter of a number when it changes, or when an added property has the less usual one', () => {
        const property = (fields: Partial<ActivityEntry>) =>
            entry({ log: 'item_types', subject_type: 'item_type_property', ...fields });
        const added = (default_filter: string) =>
            property({ event: 'created', changes: { attributes: { kind: 'number', default_filter } } });

        expect(
            lines(
                property({
                    changes: { old: { default_filter: 'exactly' }, attributes: { default_filter: 'between' } },
                }),
            ),
        ).toEqual(['Default filter: [-Exactly-]{+Between+}']);
        expect(lines(added('between'))).toEqual(['Default filter: Between']);
        expect(lines(added('exactly'))).toEqual([]);
    });

    it('says whether a property is sortable when it changes, or when an added one is', () => {
        const property = (fields: Partial<ActivityEntry>) =>
            entry({ log: 'item_types', subject_type: 'item_type_property', ...fields });
        const added = (sortable: boolean) =>
            property({ event: 'created', changes: { attributes: { kind: 'text', sortable } } });

        expect(lines(property({ changes: { old: { sortable: false }, attributes: { sortable: true } } }))).toEqual([
            'Sortable: [-No-]{+Yes+}',
        ]);
        expect(lines(added(true))).toEqual(['Sortable: Yes']);
        expect(lines(added(false))).toEqual([]);
    });

    it('says whether a property is filterable when it changes, or when an added one isn’t as its kind usually is', () => {
        const property = (fields: Partial<ActivityEntry>) =>
            entry({ log: 'item_types', subject_type: 'item_type_property', ...fields });
        const added = (attributes: Record<string, unknown>) => property({ event: 'created', changes: { attributes } });

        expect(lines(property({ changes: { old: { filterable: true }, attributes: { filterable: false } } }))).toEqual([
            'Filterable: [-Yes-]{+No+}',
        ]);
        expect(lines(added({ kind: 'text', filterable: false }))).toEqual(['Filterable: No']);
        expect(lines(added({ kind: 'long_text', filterable: true }))).toEqual(['Filterable: Yes']);
        expect(lines(added({ kind: 'text', filterable: true }))).toEqual([]);
        expect(lines(added({ kind: 'long_text', filterable: false }))).toEqual([]);
        // Recorded before properties said it.
        expect(lines(added({ kind: 'text' }))).toEqual([]);
    });

    it('says that a property became shared, without the id of the shared one', () => {
        const changed = entry({
            log: 'item_types',
            subject_type: 'item_type_property',
            changes: { old: { shared_property_id: null }, attributes: { shared_property_id: 'shared-year' } },
        });

        expect(lines(changed)).toEqual(['Shared: [-No-]{+Yes+}']);
    });

    it('names the types that got their own property once it is no longer shared', () => {
        const unshared = entry({
            log: 'item_types',
            event: 'unshared',
            subject_type: 'shared_property',
            properties: { name: 'Year', item_types: ['Books', 'Films'] },
        });

        expect(lines(unshared)).toEqual(['Item types: Books, Films']);
    });

    it('does not repeat a shared property that a type starts or stops using', () => {
        const values = { shared_property_id: 'shared-year', label: 'Year', kind: 'number', default_filter: 'exactly' };
        const event = (event: string, changes: ActivityEntry['changes']) =>
            entry({ log: 'item_types', event, subject_type: 'item_type', changes });

        expect(lines(event('shared_property_added', { attributes: values }))).toEqual([]);
        expect(lines(event('shared_property_removed', { old: values }))).toEqual([]);
    });
});

it('counts the images that each gallery gained and lost, by the name it had', () => {
    const galleries = { photos: { added: 2, removed: 1 }, damage: { added: 0, removed: 3 } };

    expect(lines(entry({ properties: { labels: { photos: 'Photos', damage: 'Damage' }, galleries } }))).toEqual([
        'Photos: +2 -1',
        'Damage: +0 -3',
    ]);
});

describe('the links to other items', () => {
    const links = (event: string, changes: object) =>
        entry({
            event,
            properties: {
                labels: { sequel: 'Sequel to', 'sequel.other': 'Prequel to' },
                items: {
                    dune: { title: 'Dune', singular: 'Book' },
                    messiah: { title: 'Dune Messiah', singular: 'Book' },
                },
                links: changes,
            },
        });

    it('show by title what each side gained and lost', () => {
        expect(
            lines(
                links('updated', {
                    sequel: { old: ['dune'], new: null },
                    'sequel.other': { old: ['dune'], new: ['dune', 'messiah'] },
                }),
            ),
        ).toEqual(['Sequel to: [-Dune-]', 'Prequel to: Dune, {+Dune Messiah+}']);
        expect(lines(links('updated', { sequel: { old: ['dune', 'messiah'], new: ['messiah', 'dune'] } }))).toEqual([
            'Sequel to: Dune Messiah, Dune (new order)',
        ]);
        expect(lines(links('created', { sequel: { old: null, new: ['dune'] } }))).toEqual(['Sequel to: {+Dune+}']);
    });
});

it('says what a property that links to items is', () => {
    const attributes = {
        kind: 'item',
        multiple: true,
        linked_item_types: ['books', 'gone'],
        two_way: true,
        other_label: 'Prequel to',
        filterable: false,
    };

    expect(
        lines(entry({ log: 'item_types', event: 'created', subject_type: 'shared_property', changes: { attributes } })),
    ).toEqual(['Item types: Books, a deleted type', 'Two-way: Yes', 'Label the other way: Prequel to']);
    expect(
        lines(
            entry({
                log: 'item_types',
                subject_type: 'item_type_property',
                changes: { old: { linked_item_types: ['books'] }, attributes: { linked_item_types: 'all' } },
            }),
        ),
    ).toEqual(['Item types: [-Books-]{+All item types+}']);
});

it('says that the validation rules of a type changed, without them', () => {
    const rules = [{ rule: 'at_least_one', properties: ['title', 'series'] }];
    const type = { log: 'item_types' as const, subject_type: 'item_type' };

    expect(
        lines(entry({ ...type, changes: { old: { validation: null }, attributes: { validation: rules } } })),
    ).toEqual(['Validation rules changed']);
});
