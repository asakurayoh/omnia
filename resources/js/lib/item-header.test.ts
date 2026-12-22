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
    pruneTemplates,
    usedProperties,
    renderHeader,
    renderZone,
    templatesMergedWithout,
    templatesTitledOnlyBy,
    templatesUsing,
    zoneEntered,
} from '@/lib/item-header';
import { withTitles } from '@/lib/entity-links';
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
    return { property, prefix, suffix };
}

function template(title: HeaderEntry[], subtitle: HeaderEntry[] = []): HeaderTemplate {
    return { title, subtitle };
}

const dune = { title: 'Dune', author: 'Frank Herbert', year: 1965, series: 'Dune', volume: 3 };

describe('fitsHeader', () => {
    it('accepts text, numbers and entities only', () => {
        expect(fitsHeader('text')).toBe(true);
        expect(fitsHeader('number')).toBe(true);
        expect(fitsHeader('entity')).toBe(true);
        expect(fitsHeader('long_text')).toBe(false);
        expect(fitsHeader('boolean')).toBe(false);
    });
});

describe('joining', () => {
    it('puts a single space between entries', () => {
        expect(renderZone([entry('author'), entry('year', '(', ')')], dune)).toBe('Frank Herbert (1965)');
    });

    it('keeps punctuation in the affixes', () => {
        expect(renderZone([entry('author', '', ','), entry('year')], dune)).toBe('Frank Herbert, 1965');
        expect(renderZone([entry('author'), entry('year', '· ')], dune)).toBe('Frank Herbert · 1965');
        expect(renderZone([entry('series'), entry('volume', 'Vol. ')], dune)).toBe('Dune Vol. 3');
    });

    it('adds no space where an affix already has one', () => {
        expect(renderZone([entry('author'), entry('year', ' (', ')')], dune)).toBe('Frank Herbert (1965)');
        expect(renderZone([entry('author', '', ', '), entry('year')], dune)).toBe('Frank Herbert, 1965');
    });

    it('adds nothing at the ends', () => {
        expect(joinEntries(['Dune'])).toBe('Dune');
        expect(joinEntries([])).toBe('');
        expect(renderZone([entry('year', ' (', ') ')], dune)).toBe(' (1965) ');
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
            title: 'Dune',
            subtitle: 'Frank Herbert (1965)',
        });
        expect(renderHeader(templates, { ...dune, year: '' })).toEqual({
            template: 1,
            title: 'Dune',
            subtitle: 'Frank Herbert',
        });
        expect(renderHeader(templates, { ...dune, author: null })).toEqual({
            template: 2,
            title: 'Dune',
            subtitle: '',
        });
    });

    it('counts zero as a value', () => {
        expect(renderHeader([template([entry('year')])], { year: 0 })?.title).toBe('0');
    });

    it('is null when no template is usable', () => {
        expect(renderHeader(templates, { author: 'Frank Herbert' })).toBeNull();
        expect(renderHeader([], dune)).toBeNull();
    });

    it('never uses a template without a title', () => {
        expect(renderHeader([template([], [entry('author')]), template([entry('title')])], dune)?.template).toBe(1);
    });
});

// `tests/header_titles.rs` runs the same cases against `Header::title`, which orders the entities.
describe('the titles the server renders too', () => {
    type Entry = { property: string; prefix?: string; suffix?: string };
    const entries = (zone: Entry[]) => zone.map(({ property, prefix, suffix }) => entry(property, prefix, suffix));

    type Case = {
        case: string;
        templates: { title: Entry[]; subtitle: Entry[] }[];
        formats?: Record<string, TextFormat>;
        values: Record<string, string | number>;
        title: string | null;
    };

    it.each(titleCases as unknown as Case[])('$case', ({ templates, formats = {}, values, title }) => {
        const properties = Object.entries(formats).map(([id, format]): Property => ({
            id,
            label: id,
            slug: id,
            kind: 'text',
            required: false,
            rules: { format },
        }));
        const header = templates.map((shape) => template(entries(shape.title), entries(shape.subtitle)));

        expect(
            renderHeader(
                header,
                withTitles(properties, values, (id) => id),
            )?.title ?? null,
        ).toBe(title);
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
        );

        expect(pruned).toEqual([template([entry('title')], [entry('author')])]);
    });

    it('keeps an untouched copy', () => {
        const copies = [template([entry('title')], [entry('author')]), template([entry('title')], [entry('author')])];

        expect(pruneTemplates(copies, books, identity)).toEqual(copies);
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
        );

        expect(pruned).toEqual([template([entry('title')], [entry('author')])]);
    });

    it('keeps extra fields, such as a row key', () => {
        const pruned = pruneTemplates([{ ...template([entry('title')]), key: 'a' }], books, (variant) => ({
            ...variant,
            key: 'new',
        }));

        expect(pruned).toEqual([{ ...template([entry('title')]), key: 'a' }]);
    });

    it('falls back to the default when no template is left', () => {
        expect(pruneTemplates([template([entry('gone')])], books, identity)).toEqual([template([entry('title')])]);
        expect(pruneTemplates([], books, identity)).toEqual([template([entry('title')])]);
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
