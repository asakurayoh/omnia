import { describe, expect, it } from 'vite-plus/test';

import {
    entityHeading,
    entityName,
    entityPages,
    linkSegments,
    linksText,
    titleTextProperty,
    withDetails,
    withTitles,
} from '@/lib/entity-links';
import { translator } from '@/lib/i18n';
import { plainText, renderHeader, type Segment, type ShownEntity } from '@/lib/item-header';
import { uncopiedHyphen } from '@/lib/property-rules';
import { shippedFormats } from '@/lib/shipped-isbn-ranges';
import type {
    Entity,
    EntityField,
    EntityType,
    HeaderEntry,
    HeaderTemplate,
    LinkValue,
    Property,
    StoredLink,
} from '@/types';

const property = (id: string, kind: Property['kind'], entityType?: string): Property => ({
    id,
    label: id,
    slug: id,
    kind,
    required: false,
    entity_type_id: entityType ?? null,
    multiple: true,
});

const entry = (id: string, prefix = '', suffix = ''): HeaderEntry => ({
    property: id,
    prefix,
    suffix,
    secondary: false,
    fields: [],
});

const author: EntityType = {
    id: 'authors',
    singular: 'Author',
    plural: 'Authors',
    gender: 'masculine',
    slug: 'authors',
    properties: [property('born', 'number'), property('name', 'text'), property('country', 'text')],
    header: {
        subtitle_position: 'below',
        templates: [
            { title: [entry('born'), entry('name')], subtitle: [entry('country')] },
            { title: [entry('name')], subtitle: [] },
        ],
    },
    sort_title: null,
    layout: null,
    validation: null,
    allows_image: false,
    has_page: false,
};

const t = translator('en');

describe('withTitles', () => {
    const book = [property('title', 'text'), property('author', 'entity', 'authors'), property('year', 'number')];
    const titles: Record<string, string | null> = { terry: 'Terry Pratchett', neil: 'Neil Gaiman', nobody: null };
    const named = (values: Parameters<typeof withTitles>[1]) =>
        withTitles(book, values, (id) => ({ name: entityName(author, titles[id], t), values: {} }), shippedFormats);

    it('has the entities in their order, and leaves the other values', () => {
        expect(named({ title: 'Good Omens', author: ['terry', 'neil'], year: 1990 })).toEqual({
            title: 'Good Omens',
            author: [
                { name: 'Terry Pratchett', values: {} },
                { name: 'Neil Gaiman', values: {} },
            ],
            year: 1990,
        });
    });

    it('names an untitled entity by its type', () => {
        expect(named({ author: ['nobody'] })).toEqual({ author: [{ name: 'Untitled author', values: {} }] });
    });

    it('feeds the header of the item, which falls back without any entity', () => {
        const templates = [
            { title: [entry('title')], subtitle: [entry('author'), entry('year', '(', ')')] },
            { title: [entry('title')], subtitle: [] },
        ];

        const rendered = renderHeader(templates, named({ title: 'Good Omens', author: ['terry', 'neil'], year: 1990 }));
        expect(rendered?.template).toBe(0);
        expect(plainText(rendered?.title ?? [])).toBe('Good Omens');
        expect(plainText(rendered?.subtitle ?? [])).toBe('Terry Pratchett, Neil Gaiman (1990)');
        expect(renderHeader(templates, named({ title: 'Foundation', year: 1951 }))?.template).toBe(1);
    });
});

describe('the values associated with entities', () => {
    const role: LinkValue = { label: 'Role', kind: 'text', entity_type_id: null, required: false };
    const names: Record<string, string> = { keanu: 'Keanu Reeves', laurence: 'Laurence Fishburne', neo: 'Neo' };
    const nameOf = (id: string) => names[id];
    const text = (links: StoredLink[], linkValue: LinkValue) => linksText(links, 'actors', nameOf, 'en', linkValue);

    it('shows each entity once, at its first place, with all its values', () => {
        const links = [
            { entity: 'keanu', value: 'Neo' },
            { entity: 'laurence', value: 'Morpheus' },
            { entity: 'keanu', value: 'Thomas Anderson' },
        ];

        expect(text(links, role)).toBe('Keanu Reeves (Neo, Thomas Anderson), Laurence Fishburne (Morpheus)');
    });

    it('shows the name alone without a value, plain ids included', () => {
        expect(text(['laurence', { entity: 'keanu' }], role)).toBe('Laurence Fishburne, Keanu Reeves');
    });

    it('shows a yes/no as its label, only when it is yes', () => {
        const lead: LinkValue = { ...role, label: 'Lead', kind: 'boolean' };

        expect(
            text([{ entity: 'keanu', value: true }, { entity: 'laurence', value: false }, { entity: 'neo' }], lead),
        ).toBe('Keanu Reeves (Lead), Laurence Fishburne, Neo');
    });

    it('shows an entity by its name, and a number, zero included', () => {
        const character: LinkValue = { ...role, kind: 'entity', entity_type_id: 'characters' };

        expect(text([{ entity: 'keanu', value: 'neo' }], character)).toBe('Keanu Reeves (Neo)');
        expect(text([{ entity: 'keanu', value: 0 }], { ...role, kind: 'number' })).toBe('Keanu Reeves (0)');
    });

    it('shows a date in words', () => {
        const from: LinkValue = { ...role, label: 'From', kind: 'date' };

        expect(text([{ entity: 'keanu', value: '1999-03' }], from)).toBe('Keanu Reeves (March 1999)');
    });

    it('leaves them out of titles, where each name is once too', () => {
        const film = [{ ...property('actors', 'entity', 'actors'), link_value: role }];
        const values = {
            actors: [
                { entity: 'keanu', value: 'Neo' },
                { entity: 'keanu', value: 'Thomas Anderson' },
            ],
        };

        const shown = (id: string) => ({ name: nameOf(id), values: {} });

        expect(withTitles(film, values, shown, shippedFormats)).toEqual({ actors: [shown('keanu')] });
        expect(withDetails(film, values, shown, shippedFormats)).toEqual({
            actors: [{ text: 'Keanu Reeves (Neo, Thomas Anderson)', secondary: false }],
        });
    });
});

describe('the fields of entities on a card', () => {
    const role: LinkValue = { label: 'Role', kind: 'text', entity_type_id: null, required: false };
    const actors: Record<string, ShownEntity> = {
        keanu: { name: 'Keanu Reeves', values: { name: 'Keanu Reeves', nationality: 'Canadian' } },
        laurence: { name: 'Laurence Fishburne', values: { name: 'Laurence Fishburne', nationality: ' ' } },
        nobody: { name: 'Untitled actor', values: {} },
    };
    const name = { property: 'name', prefix: '', suffix: '', secondary: false };
    const nationality = { property: 'nationality', prefix: '· ', suffix: '', secondary: true };
    const shown = (links: StoredLink[], fields: EntityField[], linkValue?: LinkValue) =>
        linkSegments(links, 'actors', (id) => actors[id], shippedFormats, linkValue, fields);

    it('shows each with its display, then the values associated with the entity', () => {
        const links = [
            { entity: 'keanu', value: 'Neo' },
            { entity: 'laurence', value: 'Morpheus' },
            { entity: 'keanu', value: 'Thomas Anderson' },
        ];

        expect(shown(links, [name, nationality], role)).toEqual([
            { text: 'Keanu Reeves ', secondary: false },
            { text: '· Canadian', secondary: true },
            { text: ' (Neo, Thomas Anderson), Laurence Fishburne (Morpheus)', secondary: false },
        ]);
    });

    it('leaves out an empty field, and shows the name of an entity without any', () => {
        expect(plainText(shown(['laurence', 'keanu'], [nationality]))).toBe('Laurence Fishburne, · Canadian');
        expect(plainText(shown(['nobody'], [name, nationality]))).toBe('Untitled actor');
    });

    it('puts a single space before the associated values', () => {
        const spaced = { ...nationality, prefix: '', suffix: ' ' };

        expect(plainText(shown([{ entity: 'keanu', value: 'Neo' }], [spaced], role))).toBe('Canadian (Neo)');
    });

    it('takes the fields of each property, by its id', () => {
        const film = [property('actors', 'entity', 'actors'), property('extras', 'entity', 'actors')];
        const values = withDetails(film, { actors: ['keanu'], extras: ['keanu'] }, (id) => actors[id], shippedFormats, {
            actors: [nationality],
        });

        expect(values).toEqual({
            actors: [{ text: '· Canadian', secondary: true }],
            extras: [{ text: 'Keanu Reeves', secondary: false }],
        });
    });
});

describe('the segments that name an entity', () => {
    const film = [property('actors', 'entity', 'actors')];
    const field = (key: string, changes: Partial<EntityField> = {}): EntityField => ({
        property: key,
        prefix: '',
        suffix: '',
        secondary: false,
        ...changes,
    });
    const keanu = { id: 'keanu', values: { first: 'Keanu', last: 'Reeves', nationality: 'Canadian' } };
    const entityOf = (id: string): ShownEntity =>
        id === 'keanu' ? { ...keanu, name: 'Keanu Reeves' } : { id, name: id, values: {} };
    const nationality = field('nationality', { prefix: '· ', secondary: true });
    /** The texts, with those that name an entity between brackets. */
    const marked = (segments: Segment[] | undefined) =>
        segments?.map(({ text, entity }) => (entity ? `[${entity.property}:${entity.id}:${text}]` : text)).join('');
    const onCard = (fields: EntityField[]) => {
        const { actors } = withDetails(film, { actors: ['keanu', 'laurence'] }, entityOf, shippedFormats, {
            actors: fields,
        });

        return marked(actors as Segment[]);
    };

    it('are one for each entity, without the commas nor the secondary details', () => {
        expect(onCard([])).toBe('[actors:keanu:Keanu Reeves], [actors:laurence:laurence]');
        expect(onCard([field('first'), field('last'), nationality])).toBe(
            '[actors:keanu:Keanu Reeves] · Canadian, [actors:laurence:laurence]',
        );
        expect(onCard([nationality])).toBe('[actors:keanu:· Canadian], [actors:laurence:laurence]');
    });

    it('are in the titles and the subtitles too, apart from what surrounds the entities', () => {
        const template: HeaderTemplate = {
            title: [{ ...field('actors', { prefix: 'With ', suffix: '!' }), fields: [] }],
            subtitle: [{ ...field('actors'), fields: [field('last'), nationality] }],
        };
        const rendered = renderHeader([template], withTitles(film, { actors: ['keanu'] }, entityOf, shippedFormats));

        expect(marked(rendered?.title)).toBe('With [actors:keanu:Keanu Reeves]!');
        expect(marked(rendered?.subtitle)).toBe('[actors:keanu:Reeves] · Canadian');
    });
});

describe('the format of the texts', () => {
    const isbn = { format: 'isbn' as const };
    const editions: LinkValue = { label: 'ISBN', kind: 'text', entity_type_id: null, required: false, rules: isbn };
    const book = [
        { ...property('isbn', 'text'), rules: isbn },
        { ...property('publisher', 'entity', 'publishers'), link_value: editions },
    ];
    const values = { isbn: '9782070368228', publisher: [{ entity: 'gallimard', value: '207036822X' }] };

    it('has real hyphens in a title, and hyphens that are not copied on a card', () => {
        const gallimard = { name: 'Gallimard', values: {} };
        const withHyphens = (text: string) => text.replaceAll('-', uncopiedHyphen);

        expect(withTitles(book, values, () => gallimard, shippedFormats)).toEqual({
            isbn: '978-2-07-036822-8',
            publisher: [gallimard],
        });
        expect(withDetails(book, values, () => gallimard, shippedFormats)).toEqual({
            isbn: withHyphens('978-2-07-036822-8'),
            publisher: [{ text: withHyphens('Gallimard (2-07-036822-X)'), secondary: false }],
        });
    });

    it('leaves the hyphens typed in a value that is not in the format', () => {
        expect(withDetails(book, { isbn: '978-0' }, () => ({ name: '', values: {} }), shippedFormats)).toEqual({
            isbn: '978-0',
        });
    });
});

describe('entityHeading', () => {
    const noOthers = (id: string) => ({ name: id, values: {} });
    const entity = (values: Entity['values']): Entity => ({
        id: 'frank',
        entity_type_id: 'authors',
        values,
        image: null,
        created_at: '',
        updated_at: '',
    });

    it('gives the title and the subtitle, or no title when no template is usable', () => {
        expect(
            entityHeading(
                author,
                entity({ born: 1920, name: 'Frank Herbert', country: 'USA' }),
                noOthers,
                shippedFormats,
            ),
        ).toEqual({
            title: '1920 Frank Herbert',
            subtitle: 'USA',
        });
        expect(entityHeading(author, entity({ country: 'USA' }), noOthers, shippedFormats)).toEqual({
            title: null,
            subtitle: '',
        });
    });

    it('shows the entities it links to, by their names or by the fields chosen', () => {
        const publisher: EntityType = {
            ...author,
            id: 'publishers',
            properties: [property('name', 'text'), property('country', 'entity', 'countries')],
            header: {
                subtitle_position: 'below',
                templates: [
                    {
                        title: [entry('name'), entry('country', '(', ')')],
                        subtitle: [
                            {
                                ...entry('country'),
                                fields: [
                                    { property: 'name', prefix: '', suffix: '', secondary: false },
                                    { property: 'continent', prefix: '· ', suffix: '', secondary: false },
                                ],
                            },
                        ],
                    },
                ],
            },
        };

        expect(
            entityHeading(
                publisher,
                entity({ name: 'Gollancz', country: ['uk'] }),
                () => ({
                    name: 'UK',
                    values: { name: 'United Kingdom', continent: 'Europe' },
                }),
                shippedFormats,
            ),
        ).toEqual({ title: 'Gollancz (UK)', subtitle: 'United Kingdom · Europe' });
    });
});

describe('entityPages', () => {
    const country: EntityType = { ...author, id: 'countries', slug: 'countries', has_page: true };
    const book = [property('author', 'entity', 'authors'), property('country', 'entity', 'countries')];
    const linkValue: LinkValue = { label: 'For', kind: 'entity', entity_type_id: 'countries', required: false };
    const translating = { ...property('translator', 'entity', 'authors'), link_value: linkValue };
    const pageOf = entityPages([author, country], [...book, translating], 'france');

    it('leads to the page of an entity whose type gives it one', () => {
        expect(pageOf({ id: 'japan', property: 'country' })).toBe('/entities/countries/japan');
    });

    it('leads to that of an entity associated with another, by its own type', () => {
        const segments = linkSegments(
            [{ entity: 'terry', value: 'japan' }],
            'authors',
            (id) => ({ id, name: id, values: {} }),
            shippedFormats,
            linkValue,
            [],
            'translator',
        );

        expect(plainText(segments)).toBe('terry (japan)');
        expect(segments.map(({ text, entity }) => [text, entity && pageOf(entity)])).toEqual([
            ['terry', undefined],
            [' (', undefined],
            ['japan', '/entities/countries/japan'],
            [')', undefined],
        ]);
    });

    it.each([
        ['of a type without pages', { id: 'terry', property: 'author' }],
        ['whose page this is', { id: 'france', property: 'country' }],
        ['of a property that is gone', { id: 'japan', property: 'origin' }],
    ])('leads nowhere for an entity %s', (_, entity) => {
        expect(pageOf(entity)).toBeUndefined();
    });
});

describe('titleTextProperty', () => {
    it('finds the first text of the titles, whatever comes before it', () => {
        expect(titleTextProperty(author)).toBe('name');
    });

    it('finds none in titles without text', () => {
        const header = { ...author.header, templates: [{ title: [entry('born')], subtitle: [entry('name')] }] };

        expect(titleTextProperty({ ...author, header })).toBeUndefined();
    });
});
