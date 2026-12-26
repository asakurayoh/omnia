import { describe, expect, it } from 'vite-plus/test';

import { translator } from '@/lib/i18n';
import { draftErrors, draftOf, type StoredValues } from '@/lib/item-values';
import {
    keptRules,
    lostRules,
    refusalOfRule,
    requiredByRules,
    ruleDrafts,
    type RuleDraft,
    ruleErrorsClearedBy,
    ruleErrorsOf,
    ruleFields,
    rulesWithout,
    withChangedRules,
} from '@/lib/type-rules';
import type { Property, PropertyKind, TypeRule } from '@/types';

import fixture from '../../../tests/fixtures/type-rules.json';

const property = (id: string, kind: PropertyKind = 'text', required = false): Property => ({
    id,
    label: id,
    slug: id,
    kind,
    required,
});

describe('the rules between the properties', () => {
    const properties: Property[] = fixture.properties.map((one) => ({
        ...one,
        id: one.slug,
        kind: one.kind as PropertyKind,
        required: one.required ?? false,
    }));

    // `tests/type_rules.rs` runs the same cases on the server.
    it.each(fixture.cases)('$name', ({ rules, values, errors }) => {
        const { photos, ...others } = values as Record<string, never> & { photos?: string[] };
        const saved = {
            // The form has to know the code to have no other error.
            code: 'A1',
            ...others,
            // The page has the images themselves, and sends their ids.
            photos: (photos ?? []).map((id) => ({ id, width: 1, height: 1 })),
        } as StoredValues;

        expect(draftErrors(properties, draftOf(properties, saved), () => false, [], rules as TypeRule[])).toEqual(
            errors,
        );
    });

    it('take a text that isn’t a number for a value, which has its own error', () => {
        const rules: TypeRule[] = [{ rule: 'at_least_one', properties: ['title', 'volume'] }];
        const book = [property('title'), property('volume', 'number')];

        expect(draftErrors(book, draftOf(book, {}), (name) => name === 'volume', [], rules)).toEqual({
            'values.volume': 'errors.whole_number',
        });
    });
});

const title: TypeRule = { rule: 'at_least_one', properties: ['title', 'series'] };
const volume: TypeRule = { rule: 'required_when', property: 'series', is: 'filled', properties: ['volume'] };
const rating: TypeRule = { rule: 'required_when', property: 'read', is: 'yes', properties: ['rating'] };
const players: TypeRule = { rule: 'in_order', properties: ['min', 'max'] };

describe('the fields to fill in for now', () => {
    it('are those of “at least one” while they are all empty', () => {
        expect(requiredByRules([title], {})).toEqual(new Set(['title', 'series']));
        expect(requiredByRules([title], { title: null, series: 'Dune' })).toEqual(new Set());
    });

    it('are those of a condition while it’s met, even once filled', () => {
        expect(requiredByRules([volume, rating], { read: false })).toEqual(new Set());
        expect(requiredByRules([volume, rating], { series: 'Dune', volume: 1, read: true })).toEqual(
            new Set(['volume', 'rating']),
        );
    });

    it('are never those of the other rules', () => {
        const single: TypeRule = { rule: 'at_most_one', properties: ['title', 'series'] };

        expect(requiredByRules([single, players], { title: 'a', series: 'b', min: 3, max: 1 })).toEqual(new Set());
    });
});

describe('a change of a property', () => {
    const properties = ['title', 'series', 'volume', 'read', 'rating'].map((id) => property(id));
    const errors = {
        'rules.0': 'errors.at_least_one?any=title&any=series',
        'values.volume': 'errors.required_when_filled?name=series',
        'values.rating': 'errors.required_when_yes?name=read',
        'values.read': 'errors.required',
    };
    const clearedBy = (id: string, shown: Record<string, string> = errors) =>
        ruleErrorsClearedBy(id, [title, volume, rating], properties, shown);

    it('clears the errors of the rules that it’s in, and no other', () => {
        expect(clearedBy('title')).toEqual(['rules.0']);
        expect(clearedBy('series')).toEqual(['rules.0', 'values.volume']);
        expect(clearedBy('read')).toEqual(['values.rating']);
    });

    it('leaves the error that the field has for another reason', () => {
        expect(clearedBy('series', { 'values.volume': 'errors.whole_number' })).toEqual([]);
    });

    it('turns red the fields of the rules at the top alone', () => {
        expect(ruleErrorsOf('title', [title, volume], errors)).toEqual(['rules.0']);
        expect(ruleErrorsOf('volume', [title, volume], errors)).toEqual([]);
    });
});

describe('the rules once the properties change', () => {
    const drafts = (...rules: TypeRule[]): RuleDraft[] => ruleDrafts(rules);
    const kinds = (changes: Record<string, PropertyKind | undefined> = {}) =>
        Object.entries({
            title: 'text',
            series: 'text',
            volume: 'number',
            read: 'boolean',
            rating: 'number',
            min: 'number',
            max: 'number',
            ...changes,
        }).flatMap(([key, kind]) => (kind ? [{ key, kind: kind as PropertyKind }] : []));

    it('stay when all fit', () => {
        const rules = [title, volume, rating, players];

        expect(keptRules(rules, kinds())).toEqual(rules);
    });

    it('lose a property that is gone, then go once they have too few', () => {
        const three: TypeRule = { rule: 'at_most_one', properties: ['title', 'series', 'volume'] };
        const rules = drafts(title, volume, three);
        const kept = keptRules(rules, kinds({ series: undefined }));

        expect(kept).toEqual([{ rule: 'at_most_one', properties: ['title', 'volume'], key: '2' }]);
        expect(lostRules(rules, kept).map(({ rule: { key }, lost }) => [key, lost])).toEqual([
            ['0', undefined],
            ['1', undefined],
            ['2', ['series']],
        ]);
    });

    it('go when a kind no longer fits', () => {
        expect(keptRules([rating], kinds({ read: 'text' }))).toEqual([]);
        expect(keptRules([players], kinds({ min: 'text' }))).toEqual([]);
        expect(keptRules([title, volume], kinds({ series: 'item' }))).toEqual([]);
    });

    it('go when they become the same as another', () => {
        const three: TypeRule = { rule: 'at_least_one', properties: ['volume', 'series', 'title'] };

        expect(keptRules([title, three], kinds({ volume: undefined }))).toEqual([title]);
        expect(rulesWithout([title, three], new Set(['volume']))).toEqual([title]);
    });

    it('keep what the list doesn’t show when it changes the others', () => {
        const rules = drafts(title, rating, players);
        const kept = keptRules(rules, kinds({ series: undefined }));
        const added: RuleDraft = { rule: 'at_least_one', properties: ['title', 'volume'], key: 'new' };

        expect(kept.map(({ key }) => key)).toEqual(['1', '2']);
        expect(withChangedRules(rules, kept, [kept[1], added])).toEqual([rules[0], rules[2], added]);
    });

    it('are sent by slug, whatever the key', () => {
        const slugs = [
            { key: 'series', slug: 'saga' },
            { key: 'volume', slug: 'volume' },
        ];

        expect(ruleFields(drafts(volume), slugs)).toEqual([
            { rule: 'required_when', property: 'saga', is: 'filled', properties: ['volume'] },
        ]);
    });
});

it('refuses a rule without enough properties', () => {
    expect(refusalOfRule({ rule: 'at_least_one', properties: ['title'] })).toBe('errors.rule_two_properties');
    expect(refusalOfRule({ rule: 'required_when', properties: [] })).toBe('errors.rule_one_property');
    expect(refusalOfRule({ rule: 'in_order', properties: ['min', 'min'] })).toBe('errors.rule_two_numbers');
    expect(refusalOfRule(players)).toBeUndefined();
});

it('names several properties in a message as in a sentence', () => {
    const [en, fr] = [translator('en'), translator('fr')];

    expect(en.message('errors.at_least_one?any=Title&any=Series&any=Year')).toBe(
        'Enter a value for Title, Series or Year.',
    );
    expect(fr.message('errors.at_least_one?any=Titre&any=S%C3%A9rie')).toBe('Entrez une valeur pour Titre ou Série.');
    expect(en.message('errors.at_most_one?names=Publisher&names=Note')).toBe(
        'Enter a value for only one of Publisher and Note.',
    );
});
