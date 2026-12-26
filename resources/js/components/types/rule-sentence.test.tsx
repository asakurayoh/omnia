import { renderToStaticMarkup } from 'react-dom/server';
import { expect, it, vi } from 'vite-plus/test';

import { RuleSentence, ruleText } from '@/components/types/rule-sentence';
import { type Locale, translator } from '@/lib/i18n';
import type { TypeRule } from '@/types';

const locale = vi.hoisted(() => ({ current: 'en' }));
vi.mock('@inertiajs/react', () => ({ usePage: () => ({ props: { locale: locale.current } }) }));

const rules: [TypeRule, string, string][] = [
    [
        { rule: 'at_least_one', properties: ['A', 'B', 'C'] },
        'A, B or C must have a value',
        'A, B ou C doit avoir une valeur',
    ],
    [
        { rule: 'at_most_one', properties: ['A', 'B'] },
        'No more than one of A and B can have a value',
        'Pas plus d’une propriété parmi A et B ne peut avoir une valeur',
    ],
    [{ rule: 'in_order', properties: ['A', 'B'] }, 'A must not be above B', 'A ne doit pas dépasser B'],
    [
        { rule: 'required_when', property: 'A', is: 'filled', properties: ['B'] },
        'B is required when A has a value',
        'B est obligatoire quand A a une valeur',
    ],
    [
        { rule: 'required_when', property: 'A', is: 'empty', properties: ['B', 'C'] },
        'B and C are required when A has no value',
        'B et C sont obligatoires quand A n’a aucune valeur',
    ],
    [
        { rule: 'required_when', property: 'A', is: 'yes', properties: ['B'] },
        'B is required when A is Yes',
        'B est obligatoire quand A est à Oui',
    ],
    [
        { rule: 'required_when', property: 'A', is: 'no', properties: ['B'] },
        'B is required when A is No',
        'B est obligatoire quand A est à Non',
    ],
];

it.each(rules)('reads as a sentence: %j', (rule, en, fr) => {
    for (const [language, sentence] of [
        ['en', en],
        ['fr', fr],
    ] as [Locale, string][]) {
        locale.current = language;
        const markup = renderToStaticMarkup(<RuleSentence rule={rule} labelOf={(property) => property} />);

        expect(ruleText(rule, (property) => property, translator(language))).toBe(sentence);
        expect(markup.replace(/<[^>]+>/g, '')).toBe(sentence);
        expect(markup).toContain('<strong class="font-semibold">A</strong>');
    }
});
