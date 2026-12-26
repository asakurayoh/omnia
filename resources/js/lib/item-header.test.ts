import { describe, expect, it } from 'vite-plus/test';

import {
    addableProperties,
    copyIndices,
    defaultTemplates,
    type HeaderProperty,
    generateFallbacks,
    insertFallbacks,
    fitsHeader,
    joinEntries,
    plainText,
    propertiesLeavingHeader,
    pruneTemplates,
    usedProperties,
    renderHeader,
    renderZone,
    type Segment,
    templatesMergedWithout,
    templatesTitledOnlyBy,
    templatesUsing,
    withOwnType,
    zoneEntered,
} from '@/lib/item-header';
import { shownTexts, withTitles } from '@/lib/entity-links';
import type { StoredValues } from '@/lib/item-values';
import { shippedFormats } from '@/lib/shipped-isbn-ranges';
import type { HeaderEntry, HeaderTemplate, Property, TextFormat } from '@/types';

import titleCases from '../../../tests/fixtures/header-titles.json';

const books: HeaderProperty[] = [
    { key: 'title', label: 'Title', kind: 'text', required: true },
    { key: 'author', label: 'Author', kind: 'text', required: false },
    { key: 'year', label: 'Year', kind: 'number', required: false },
    { key: 'publisher', label: 'Publisher', kind: 'text', required: false },
    { key: 'summary', label: 'Summary', kind: 'long_text', required: false },
    { key: 'read', label: 'Read', kind: 'boolean', required: false },
];

function entry(property: string, prefix = '', suffix = ''): HeaderEntry {
    return { property, prefix, suffix, secondary: false, fields: [] };
}

function secondary(entry: HeaderEntry): HeaderEntry {
    return { ...entry, secondary: true };
}

function template(title: HeaderEntry[], subtitle: HeaderEntry[] = []): HeaderTemplate {
    return { title, subtitle };
}

const dune = { title: 'Dune', author: 'Frank Herbert', year: 1965, series: 'Dune', volume: 3 };

/** An entry that shows these fields of each entity. */
function withFields(entry: HeaderEntry, ...fields: HeaderEntry[]): HeaderEntry {
    return { ...entry, fields: fields.map(({ fields: _none, ...field }) => field) };
}

const noFields = () => [];

const normal = (text: string): Segment => ({ text, secondary: false });

describe('fitsHeader', () => {
    it('accepts text, numbers, dates and entities only', () => {
        expect(fitsHeader({ kind: 'text' })).toBe(true);
        expect(fitsHeader({ kind: 'number' })).toBe(true);
        expect(fitsHeader({ kind: 'date' })).toBe(true);
        expect(fitsHeader({ kind: 'entity' })).toBe(true);
        expect(fitsHeader({ kind: 'long_text' })).toBe(false);
        expect(fitsHeader({ kind: 'boolean' })).toBe(false);
        expect(fitsHeader({ kind: 'url' })).toBe(false);
    });

    it('refuses the entities of the type itself, whose title would need itself', () => {
        const [parent, country] = withOwnType(
            [
                { key: 'parent', label: 'Parent', kind: 'entity', required: false, entity_type_id: 'publishers' },
                { key: 'country', label: 'Country', kind: 'entity', required: false, entity_type_id: 'countries' },
            ] satisfies HeaderProperty[],
            'publishers',
        );

        expect([fitsHeader(parent), fitsHeader(country)]).toEqual([false, true]);
        expect(defaultTemplates([parent])).toEqual([]);
        expect(propertiesLeavingHeader([template([entry('parent')])], [parent])).toEqual(new Set(['parent']));
    });
});

describe('joining', () => {
    it('puts a single space between entries', () => {
        expect(plainText(renderZone([entry('author'), entry('year', '(', ')')], dune))).toBe('Frank Herbert (1965)');
    });

    it('keeps punctuation in the affixes', () => {
        expect(plainText(renderZone([entry('author', '', ','), entry('year')], dune))).toBe('Frank Herbert, 1965');
        expect(plainText(renderZone([entry('author'), entry('year', '· ')], dune))).toBe('Frank Herbert · 1965');
        expect(plainText(renderZone([entry('series'), entry('volume', 'Vol. ')], dune))).toBe('Dune Vol. 3');
    });

    it('adds no space where an affix already has one', () => {
        expect(plainText(renderZone([entry('author'), entry('year', ' (', ')')], dune))).toBe('Frank Herbert (1965)');
        expect(plainText(renderZone([entry('author', '', ', '), entry('year')], dune))).toBe('Frank Herbert, 1965');
    });

    it('adds nothing at the ends', () => {
        expect(joinEntries([[normal('Dune')]])).toEqual([normal('Dune')]);
        expect(joinEntries([])).toEqual([]);
        expect(plainText(renderZone([entry('year', ' (', ') ')], dune))).toBe(' (1965) ');
    });

    it('sets a secondary value apart with its affixes, and leaves the space outside', () => {
        expect(renderZone([entry('title'), secondary(entry('year', '(', ')'))], dune)).toEqual([
            normal('Dune'),
            normal(' '),
            { text: '(1965)', secondary: true },
        ]);
    });
});

describe('the fields of entities', () => {
    const terry = { name: 'Terry Pratchett', values: { name: 'Terry Pratchett', country: 'British' } };
    const frank = { name: 'Frank Herbert', values: { name: 'Frank Herbert' } };
    const author = withFields(entry('author'), entry('name'), secondary(entry('country', '· ')));

    it('has the display of each field, commas and affixes of the list being normal', () => {
        expect(
            renderZone([{ ...author, prefix: 'by ' }, entry('year')], { author: [terry, frank], year: 1990 }),
        ).toEqual([
            normal('by Terry Pratchett '),
            { text: '· British', secondary: true },
            normal(', Frank Herbert'),
            normal(' '),
            normal('1990'),
        ]);
    });

    it('has the display of the whole without any field', () => {
        expect(renderZone([secondary(entry('author', '(', ')'))], { author: [terry, frank] })).toEqual([
            { text: '(Terry Pratchett, Frank Herbert)', secondary: true },
        ]);
    });

    it('tells templates apart, and goes with the entry in the fallbacks', () => {
        const plain = template([entry('title')], [entry('author')]);
        const full = template([entry('title')], [author, entry('year')]);

        expect(copyIndices([plain, template([entry('title')], [author])])).toEqual([]);
        expect(generateFallbacks(full, books)[0]).toEqual(template([entry('title')], [author]));
    });

    it('goes once the property links elsewhere, and copies with it', () => {
        const templates = [template([entry('title')], [author]), template([entry('title')], [entry('author')])];
        const choices = (ids: string[]) => () =>
            ids.map((id): Property => ({ id, label: id, slug: id, kind: 'text', required: false }));

        expect(pruneTemplates(templates, books, (variant) => variant, choices(['name', 'country']))).toEqual(templates);
        expect(pruneTemplates(templates, books, (variant) => variant, choices(['city']))).toEqual([templates[1]]);
    });
});

describe('renderHeader', () => {
    const templates = [
        template([entry('title')], [entry('author'), entry('year', '(', ')')]),
        template([entry('title')], [entry('author')]),
        template([entry('title')]),
    ];

    it('uses the first template whose properties all have a value', () => {
        expect(renderHeader(templates, dune)).toEqual({
            template: 0,
            title: [normal('Dune')],
            subtitle: [normal('Frank Herbert'), normal(' '), normal('(1965)')],
        });
        expect(renderHeader(templates, { ...dune, year: '' })).toEqual({
            template: 1,
            title: [normal('Dune')],
            subtitle: [normal('Frank Herbert')],
        });
        expect(renderHeader(templates, { ...dune, author: null })).toEqual({
            template: 2,
            title: [normal('Dune')],
            subtitle: [],
        });
    });

    it('counts zero as a value', () => {
        expect(renderHeader([template([entry('year')])], { year: 0 })?.title).toEqual([normal('0')]);
    });

    it('is null when no template is usable', () => {
        expect(renderHeader(templates, { author: 'Frank Herbert' })).toBeNull();
        expect(renderHeader([], dune)).toBeNull();
    });

    it('never uses a template without a title', () => {
        expect(renderHeader([template([], [entry('author')]), template([entry('title')])], dune)?.template).toBe(1);
    });
});

// `tests/header_titles.rs` runs the same cases against `Header::heading`, which orders the entities.
describe('the titles the server renders too', () => {
    type Entry = Partial<Omit<HeaderEntry, 'fields'>> & { property: string; fields?: Entry[] };
    const entries = (zone: Entry[] = []): HeaderEntry[] =>
        zone.map((shape) => ({ ...entry(shape.property), ...shape, fields: entries(shape.fields) }));

    type Case = {
        case: string;
        templates: { title: Entry[]; subtitle: Entry[] }[];
        formats?: Record<string, TextFormat>;
        values: StoredValues;
        entities?: Record<string, { title: string; values: StoredValues }>;
        title: string | null;
        subtitle?: string;
    };

    it.each(titleCases as unknown as Case[])('$case', (titled) => {
        const { templates, formats = {}, values, entities = {}, title, subtitle } = titled;
        const properties = ['name', 'alias', 'number', 'born', 'authors'].map((id): Property => ({
            id,
            label: id,
            slug: id,
            kind: id === 'authors' ? 'entity' : id === 'born' ? 'date' : 'text',
            required: false,
            rules: formats[id] && { format: formats[id] },
        }));
        const header = templates.map((shape) => template(entries(shape.title), entries(shape.subtitle)));

        const rendered = renderHeader(
            header,
            withTitles(
                properties,
                values,
                (id) => ({
                    name: entities[id].title,
                    values: shownTexts(properties, entities[id].values, shippedFormats),
                }),
                shippedFormats,
            ),
        );

        expect(rendered && plainText(rendered.title)).toBe(title);
        expect(plainText(rendered?.subtitle ?? [])).toBe(subtitle ?? '');
    });
});

describe('generateFallbacks', () => {
    const full = template([entry('title')], [entry('author'), entry('year', '(', ')')]);

    it('removes optional properties, from the most complete to the simplest', () => {
        expect(generateFallbacks(full, books)).toEqual([
            template([entry('title')], [entry('author')]),
            template([entry('title')], [entry('year', '(', ')')]),
            template([entry('title')]),
        ]);
    });

    it('skips copies of existing templates', () => {
        expect(generateFallbacks(full, books, [full, template([entry('title')])])).toEqual([
            template([entry('title')], [entry('author')]),
            template([entry('title')], [entry('year', '(', ')')]),
        ]);
    });

    it('tells templates apart by their affixes', () => {
        expect(generateFallbacks(full, books, [template([entry('title')], [entry('year')])])).toHaveLength(3);
    });

    it('keeps the display of each property, which tells templates apart too', () => {
        const title = entry('title');
        const year = secondary(entry('year'));

        expect(generateFallbacks(template([title, year], [entry('author')]), books, [template([title])])).toEqual([
            template([title, year]),
            template([title], [entry('author')]),
        ]);
        expect(
            generateFallbacks(template([title, year], [entry('author')]), books, [template([title, entry('year')])]),
        ).toHaveLength(3);
    });

    it('skips variants with an empty title', () => {
        expect(generateFallbacks(template([entry('author')], [entry('year')]), books)).toEqual([
            template([entry('author')]),
        ]);
    });

    it('has nothing to generate without optional properties', () => {
        expect(generateFallbacks(template([entry('title')]), books)).toEqual([]);
    });

    it('stops at the limit', () => {
        expect(generateFallbacks(full, books, [], 1)).toHaveLength(1);
    });

    it('inserts the fallbacks right after their template', () => {
        const other = template([entry('publisher')]);
        const inserted = insertFallbacks([full, other], 0, books, (variant) => variant);

        expect(inserted).toEqual([
            full,
            template([entry('title')], [entry('author')]),
            template([entry('title')], [entry('year', '(', ')')]),
            template([entry('title')]),
            other,
        ]);
    });
});

describe('defaultTemplates', () => {
    it('titles with the first required text', () => {
        const properties: HeaderProperty[] = [{ key: 'isbn', label: 'ISBN', kind: 'text', required: false }, ...books];

        expect(defaultTemplates(properties)).toEqual([template([entry('title')])]);
    });

    it('falls back to the first text, then the first number', () => {
        expect(defaultTemplates(books.slice(1))).toEqual([template([entry('author')])]);
        expect(defaultTemplates(books.filter(({ kind }) => kind !== 'text'))).toEqual([template([entry('year')])]);
        expect(defaultTemplates([{ key: 'publisher', label: 'Publisher', kind: 'entity', required: true }])).toEqual([
            template([entry('publisher')]),
        ]);
    });

    it('has no template when nothing can be a title', () => {
        expect(defaultTemplates(books.slice(4))).toEqual([]);
    });
});

describe('pruneTemplates', () => {
    const identity = (variant: HeaderTemplate) => variant;

    it('drops entries of properties that are gone or no longer fit a header', () => {
        const properties = books.map((property) =>
            property.key === 'year' ? { ...property, kind: 'boolean' as const } : property,
        );
        const pruned = pruneTemplates(
            [template([entry('title')], [entry('author'), entry('year'), entry('publisher')])],
            properties.filter(({ key }) => key !== 'publisher'),
            identity,
            noFields,
        );

        expect(pruned).toEqual([template([entry('title')], [entry('author')])]);
    });

    it('keeps an untouched copy', () => {
        const copies = [template([entry('title')], [entry('author')]), template([entry('title')], [entry('author')])];

        expect(pruneTemplates(copies, books, identity, noFields)).toEqual(copies);
    });

    it('drops templates left without a title and merges the ones a removal made identical', () => {
        const pruned = pruneTemplates(
            [
                template([entry('title')], [entry('author'), entry('year')]),
                template([entry('title')], [entry('author')]),
                template([entry('publisher')]),
            ],
            books.filter(({ key }) => key !== 'year' && key !== 'publisher'),
            identity,
            noFields,
        );

        expect(pruned).toEqual([template([entry('title')], [entry('author')])]);
    });

    it('keeps extra fields, such as a row key', () => {
        const pruned = pruneTemplates(
            [{ ...template([entry('title')]), key: 'a' }],
            books,
            (variant) => ({ ...variant, key: 'new' }),
            noFields,
        );

        expect(pruned).toEqual([{ ...template([entry('title')]), key: 'a' }]);
    });

    it('falls back to the default when no template is left', () => {
        expect(pruneTemplates([template([entry('gone')])], books, identity, noFields)).toEqual([
            template([entry('title')]),
        ]);
        expect(pruneTemplates([], books, identity, noFields)).toEqual([template([entry('title')])]);
    });
});

describe('the Properties dialog helpers', () => {
    const templates = [
        template([entry('title')], [entry('author'), entry('year')]),
        template([entry('title')], [entry('author')]),
        template([entry('title'), entry('year')]),
    ];

    it('finds the templates a removal would leave without a title', () => {
        expect(templatesTitledOnlyBy(templates, new Set(['title']))).toEqual([0, 1]);
        expect(templatesTitledOnlyBy(templates, new Set(['title', 'year']))).toEqual([0, 1, 2]);
        expect(templatesTitledOnlyBy(templates, new Set(['author']))).toEqual([]);
    });

    it('finds the templates using a property', () => {
        expect(templatesUsing(templates, 'author')).toEqual([0, 1]);
        expect(templatesUsing(templates, 'publisher')).toEqual([]);
    });

    it('finds the copies of an earlier template', () => {
        expect(copyIndices([templates[1], templates[2], templates[1]])).toEqual([2]);
        expect(copyIndices(templates)).toEqual([]);
    });

    it('finds the templates merged into an earlier one', () => {
        expect(templatesMergedWithout(templates, new Set(['year']))).toEqual([1]);
        expect(templatesMergedWithout(templates, new Set(['author']))).toEqual([]);
    });
});

describe('usedProperties', () => {
    it('lists each property the templates use once', () => {
        expect(
            usedProperties([template([entry('title')], [entry('author')]), template([entry('title'), entry('year')])]),
        ).toEqual(['title', 'author', 'year']);
    });
});

describe('addableProperties', () => {
    it('lists the text and number properties the template doesn’t use, in order', () => {
        expect(addableProperties(template([entry('title')]), books).map(({ key }) => key)).toEqual([
            'author',
            'year',
            'publisher',
        ]);
    });

    it('leaves out a property in either zone', () => {
        expect(
            addableProperties(template([entry('title')], [entry('author'), entry('year')]), books).map(
                ({ key }) => key,
            ),
        ).toEqual(['publisher']);
    });

    it('is empty once every eligible property is used', () => {
        expect(
            addableProperties(template([entry('title'), entry('publisher')], [entry('author'), entry('year')]), books),
        ).toEqual([]);
    });
});

describe('zoneEntered', () => {
    const before = template([entry('title')], [entry('author'), entry('year', '(', ')')]);

    it('names the zone a dragged property moved into', () => {
        expect(
            zoneEntered(before, template([entry('title'), entry('author')], [entry('year', '(', ')')]), 'author'),
        ).toBe('title');
        expect(zoneEntered(before, template([], [entry('title'), entry('author'), entry('year')]), 'title')).toBe(
            'subtitle',
        );
    });

    it('is none while the property stays in its zone', () => {
        expect(
            zoneEntered(before, template([entry('title')], [entry('year'), entry('author')]), 'author'),
        ).toBeUndefined();
        expect(zoneEntered(before, before, 'title')).toBeUndefined();
    });
});
