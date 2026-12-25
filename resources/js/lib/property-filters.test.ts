import { describe, expect, it } from 'vite-plus/test';

import { draftsFor } from '@/lib/filter-drafts';
import {
    draftIn,
    draftsOf,
    entityListHref,
    type FilterDrafts,
    filtersOf,
    isFilterable,
    isRefusedNumber,
    isSortable,
    modeOf,
    modesOf,
    type RangeDraft,
    withMode,
} from '@/lib/property-filters';
import type { AppliedFilters, Property, PropertyKind } from '@/types';

const property = (slug: string, kind: PropertyKind, changes: Partial<Property> = {}): Property => ({
    id: `id-${slug}`,
    label: slug,
    slug,
    kind,
    required: false,
    ...changes,
});

const properties = [
    property('title', 'text'),
    property('year', 'number'),
    property('pages', 'number', { default_filter: 'between' }),
    property('read', 'boolean'),
    property('author', 'entity'),
];

const range = (changes: Partial<RangeDraft> = {}): RangeDraft => ({
    mode: 'exactly',
    exactly: '',
    from: '',
    to: '',
    ...changes,
});

describe('isFilterable', () => {
    it('is what the property says, whatever its kind usually is', () => {
        expect(isFilterable(property('summary', 'long_text', { filterable: true }))).toBe(true);
        expect(isFilterable(property('site', 'url', { filterable: true }))).toBe(true);
        expect(isFilterable(property('title', 'text', { filterable: false }))).toBe(false);
    });

    it('depends on the kind until the property says it', () => {
        expect([...properties, property('summary', 'long_text'), property('site', 'url')].filter(isFilterable)).toEqual(
            properties,
        );
    });
});

describe('isSortable', () => {
    it('is only what the property says', () => {
        expect(properties.some(isSortable)).toBe(false);
        expect(properties.map((property) => ({ ...property, sortable: true })).every(isSortable)).toBe(true);
    });

    it('is never a long text, a web address, nor several entities', () => {
        for (const refused of [
            property('summary', 'long_text', { sortable: true }),
            property('site', 'url', { sortable: true }),
            property('authors', 'entity', { sortable: true, multiple: true }),
        ]) {
            expect(isSortable(refused)).toBe(false);
        }
    });
});

describe('draftsOf', () => {
    it('starts a number as its property says', () => {
        expect(draftsOf(properties, {})).toEqual({
            'id-title': '',
            'id-year': range(),
            'id-pages': range({ mode: 'between' }),
            'id-read': '',
            'id-author': '',
        });
    });

    it('takes the way to filter a number from the address first', () => {
        const drafts = draftsOf(properties, { title: 'dune', year: { to: '1999' }, pages: '412', read: 'yes' });

        expect(drafts).toMatchObject({
            'id-title': 'dune',
            'id-year': range({ mode: 'between', to: '1999' }),
            'id-pages': range({ exactly: '412' }),
            'id-read': 'yes',
        });
    });
});

describe('filtersOf', () => {
    it('gives back the filters of the address', () => {
        const filters = { title: 'dune', year: { from: '1960', to: '1969' }, pages: '412', read: 'no', author: '01J' };

        expect(filtersOf(properties, draftsOf(properties, filters))).toEqual(filters);
        expect(Object.keys(filtersOf(properties, draftsOf(properties, filters)))).toEqual(Object.keys(filters));
    });

    it('leaves out what filters nothing', () => {
        const drafts = {
            'id-title': '  ',
            'id-year': range({ exactly: '1965.5', from: '1960' }),
            'id-pages': range({ mode: 'between', from: '99999999999999999999', to: ' 0400 ' }),
        };

        expect(filtersOf(properties, drafts)).toEqual({ pages: { to: '400' } });
    });
});

describe('draftsFor', () => {
    const fields = {
        draftsOf: (applied: AppliedFilters) => draftsOf(properties, applied),
        filtersOf: (drafts: FilterDrafts) => filtersOf(properties, drafts),
    };

    it('keeps what was typed while the list says the same', () => {
        const drafts = { ...draftsOf(properties, {}), 'id-title': 'dune ', 'id-year': range({ mode: 'between' }) };

        expect(draftsFor(fields, { title: 'dune' }, drafts)).toBe(drafts);
    });

    it('follows a list whose filters changed', () => {
        const drafts = draftsOf(properties, { title: 'dune', read: 'yes' });

        expect(draftsFor(fields, {}, drafts)).toEqual(draftsOf(properties, {}));
    });
});

describe('the filter of a date', () => {
    const bought = property('bought', 'date');

    it('holds one date, or a period whose ends can each be empty', () => {
        expect(draftsOf([bought], {})).toEqual({ 'id-bought': range() });
        expect(draftsOf([{ ...bought, default_filter: 'between' }], {})).toEqual({
            'id-bought': range({ mode: 'between' }),
        });
        expect(draftsOf([bought], { bought: '1965-08' })).toEqual({ 'id-bought': range({ exactly: '1965-08' }) });
        expect(draftsOf([bought], { bought: { from: '1965-03' } })).toEqual({
            'id-bought': range({ mode: 'between', from: '1965-03' }),
        });
    });

    it('is in the address as it is stored, without its empty ends', () => {
        const between = (ends: Partial<RangeDraft>) => ({ 'id-bought': range({ mode: 'between', ...ends }) });

        expect(filtersOf([bought], { 'id-bought': range({ exactly: '0476-09' }) })).toEqual({ bought: '0476-09' });
        expect(filtersOf([bought], { 'id-bought': range() })).toEqual({});
        expect(filtersOf([bought], between({ from: '1965-03', to: '1990' }))).toEqual({
            bought: { from: '1965-03', to: '1990' },
        });
        expect(filtersOf([bought], between({ to: '1990' }))).toEqual({ bought: { to: '1990' } });
        expect(filtersOf([bought], between({}))).toEqual({});
    });
});

describe('the filter of an empty or a filled value', () => {
    const everyKind = [...properties, property('bought', 'date'), property('site', 'url')];
    const year = property('year', 'number', { default_filter: 'between' });

    it('goes from the address to the fields and back, whatever the kind', () => {
        const filters = Object.fromEntries(everyKind.map(({ slug }) => [slug, { is: 'empty' as const }]));
        const drafts = draftsOf(everyKind, filters);

        expect(Object.values(drafts)).toEqual(everyKind.map(() => ({ is: 'empty' })));
        expect(filtersOf(everyKind, drafts)).toEqual(filters);
    });

    it('is not the text that says so', () => {
        expect(filtersOf(properties, { 'id-title': 'empty' })).toEqual({ title: 'empty' });
    });

    it('comes after the other ways to filter, but for a yes/no and a link, which have a single select', () => {
        expect(modesOf('text')).toEqual(['contains', 'empty', 'filled']);
        expect(modesOf('number')).toEqual(['exactly', 'between', 'empty', 'filled']);
        expect(modesOf('date')).toEqual(['exactly', 'between', 'empty', 'filled']);
        expect(modesOf('entity')).toEqual(['is', 'empty', 'filled']);
        expect([...modesOf('boolean'), ...modesOf('url')]).toEqual([]);
    });

    it('is the way that shows', () => {
        expect(modeOf('text', { is: 'filled' })).toBe('filled');
        expect(modeOf('text', 'dune')).toBe('contains');
        expect(modeOf('entity', '')).toBe('is');
        expect(modeOf('number', range({ mode: 'between' }))).toBe('between');
        expect(modeOf('date', range())).toBe('exactly');
    });

    it('takes the place of the value, and gives it back empty', () => {
        expect(draftIn(year, range({ exactly: '2018' }), 'empty')).toEqual({ is: 'empty' });
        expect(draftIn(year, { is: 'empty' }, 'filled')).toEqual({ is: 'filled' });
        expect(draftIn(year, { is: 'empty' }, 'exactly')).toEqual(range());
        expect(draftIn(year, range({ exactly: '2018' }), 'between')).toEqual(range({ mode: 'between', from: '2018' }));
        expect(draftIn(property('title', 'text'), { is: 'filled' }, 'contains')).toBe('');
        expect(draftIn(property('bought', 'date'), { is: 'filled' }, 'between')).toEqual(range({ mode: 'between' }));
    });
});

describe('isRefusedNumber', () => {
    it('accepts a whole number, or nothing', () => {
        expect(['', ' ', '1965', '-3'].some(isRefusedNumber)).toBe(false);
        expect(['1965.5', '99999999999999999999'].every(isRefusedNumber)).toBe(true);
    });
});

describe('withMode', () => {
    it('keeps the number', () => {
        const from2018 = range({ mode: 'between', from: '2018' });

        expect(withMode(range({ exactly: '2018' }), 'between')).toEqual(from2018);
        expect(withMode(from2018, 'exactly')).toEqual(range({ exactly: '2018' }));
        expect(withMode(range({ mode: 'between', to: '2020' }), 'exactly')).toEqual(range({ exactly: '2020' }));
        expect(withMode(from2018, 'between')).toBe(from2018);
    });
});

describe('entityListHref', () => {
    const books = { slug: 'books' };
    const byYear = { by: 'year', direction: 'desc' } as const;
    const author = property('author', 'entity');
    const leadsTo = (href: string | undefined) => {
        const [path, query] = href?.split('?') ?? [];

        return { path, query: Object.fromEntries(new URLSearchParams(query)) };
    };

    it('filters the list of a type by the entity alone, in the same order', () => {
        expect(leadsTo(entityListHref(books, author, 'frank', byYear))).toEqual({
            path: '/collection/books',
            query: { 'filters[author]': 'frank', sort: 'year', direction: 'desc' },
        });
    });

    it('limits every item to those of the entity of a shared property, filterable or not', () => {
        const shared = property('author', 'entity', { shared_property_id: 'shared', filterable: false });

        expect(leadsTo(entityListHref(undefined, shared, 'frank', { by: 'title', direction: 'asc' }))).toEqual({
            path: '/',
            query: { entity: 'frank', sort: 'title', direction: 'asc' },
        });
    });

    it('leads nowhere from a list that cannot be limited by the property', () => {
        const unfiltered = property('author', 'entity', { shared_property_id: 'shared', filterable: false });

        expect(entityListHref(books, unfiltered, 'frank', byYear)).toBeUndefined();
        expect(entityListHref(undefined, author, 'frank', byYear)).toBeUndefined();
    });
});
