import { describe, expect, it } from 'vite-plus/test';

import { type HeaderProperty, newEntry } from '@/lib/item-header';
import {
    addableToLines,
    defaultLines,
    filledLines,
    fitsSortTitle,
    lineEntered,
    newLine,
    propertiesLeavingSortTitle,
} from '@/lib/sort-title';

const property = (key: string, changes: Partial<HeaderProperty> = {}): HeaderProperty => ({
    key,
    label: key,
    kind: 'text',
    required: false,
    ...changes,
});
const title = property('title');
const year = property('year', { kind: 'number' });
const series = property('series', { kind: 'entity' });
const authors = property('authors', { kind: 'entity', multiple: true });
const summary = property('summary', { kind: 'long_text' });
const properties = [title, year, series, authors, summary];

describe('fitsSortTitle', () => {
    it('takes the kinds that have an order, and a link to a single entity of another type', () => {
        expect(properties.filter(fitsSortTitle)).toEqual([title, year, series]);
        expect(fitsSortTitle(property('read', { kind: 'boolean' }))).toBe(true);
        expect(fitsSortTitle(property('bought', { kind: 'date' }))).toBe(true);
        expect(fitsSortTitle(property('site', { kind: 'url' }))).toBe(false);
        expect(fitsSortTitle({ ...series, links_to_own_type: true })).toBe(false);
    });
});

describe('defaultLines', () => {
    const template = { title: [newEntry('title')], subtitle: [newEntry('authors'), newEntry('year')] };

    it('has the properties of the first template that fit, each on its line', () => {
        expect(defaultLines([template, { title: [newEntry('series')], subtitle: [] }], properties)).toEqual([
            ['title'],
            ['year'],
        ]);
    });

    it('is an empty line when none fits', () => {
        expect(defaultLines([], properties)).toEqual([[]]);
        expect(defaultLines([{ title: [newEntry('authors')], subtitle: [] }], properties)).toEqual([[]]);
    });
});

describe('the lines of a form', () => {
    it('leaves out the empty ones', () => {
        const filled = newLine(['title']);

        expect(filledLines([newLine(), filled, newLine()])).toEqual([filled]);
    });

    it('adds a fitting property that no line has', () => {
        expect(addableToLines([newLine(['title']), newLine()], properties)).toEqual([year, series]);
    });
});

describe('lineEntered', () => {
    const [first, second] = [newLine(['title', 'year']), newLine()];

    it('is the line that a property moved into, until it comes back', () => {
        const moved = [
            { ...first, properties: ['title'] },
            { ...second, properties: ['year'] },
        ];

        expect(lineEntered([first, second], moved, 'year')).toBe(second.key);
        expect(lineEntered([first, second], [first, second], 'year')).toBeUndefined();
    });
});

describe('propertiesLeavingSortTitle', () => {
    it('finds those that are gone or that no longer fit', () => {
        const changed = [title, { ...series, multiple: true }];

        expect([...propertiesLeavingSortTitle([['series', 'year'], ['title']], changed)]).toEqual(['series', 'year']);
        expect(propertiesLeavingSortTitle([['title']], properties).size).toBe(0);
    });
});
