import {
    ArrowUpNarrowWideIcon,
    CircleDotIcon,
    GitCompareArrowsIcon,
    ListChecksIcon,
    type LucideIcon,
} from 'lucide-react';
import { Fragment, type ReactNode } from 'react';

import { type Translate, type TranslationKey, useTranslation } from '@/lib/i18n';
import type { TypeRule } from '@/types';

export const ruleKinds: { rule: TypeRule['rule']; icon: LucideIcon; label: TranslationKey; hint: TranslationKey }[] = [
    {
        rule: 'at_least_one',
        icon: ListChecksIcon,
        label: 'type_rules.at_least_one',
        hint: 'type_rules.at_least_one_hint',
    },
    {
        rule: 'required_when',
        icon: GitCompareArrowsIcon,
        label: 'type_rules.required_when',
        hint: 'type_rules.required_when_hint',
    },
    {
        rule: 'at_most_one',
        icon: CircleDotIcon,
        label: 'type_rules.at_most_one',
        hint: 'type_rules.at_most_one_hint',
    },
    { rule: 'in_order', icon: ArrowUpNarrowWideIcon, label: 'type_rules.in_order', hint: 'type_rules.in_order_hint' },
];

/** The sentence of a rule: its key, and the properties that it names by placeholder. Its condition is a clause of its own. */
function sentenceOf(rule: TypeRule): { key: TranslationKey; names: Record<string, string[]> } {
    const { properties } = rule;
    switch (rule.rule) {
        case 'at_least_one':
            return { key: 'type_rules.at_least_one_sentence', names: { any: properties } };
        case 'at_most_one':
            return { key: 'type_rules.at_most_one_sentence', names: { names: properties } };
        case 'in_order':
            return {
                key: 'type_rules.in_order_sentence',
                names: { first: properties.slice(0, 1), second: properties.slice(1) },
            };
        case 'required_when':
            return {
                key: `type_rules.required_when_sentence_${properties.length === 1 ? 'one' : 'other'}`,
                names: { names: properties },
            };
    }
}

type LabelOf = (property: string) => string;

/** A rule as a sentence without its period, like “Title or Series must have a value”. */
export function ruleText(rule: TypeRule, labelOf: LabelOf, t: Translate): string {
    const { key, names } = sentenceOf(rule);
    const values = Object.entries(names).map(([name, properties]) => [
        name,
        (name === 'any' ? t.either : t.list)(properties.map(labelOf)),
    ]);

    return t(key, {
        ...Object.fromEntries(values),
        ...(rule.rule === 'required_when'
            ? { condition: t(`type_rules.${rule.is}_sentence`, { name: labelOf(rule.property) }) }
            : {}),
    });
}

/** The same with the properties in bold. */
export function RuleSentence({ rule, labelOf }: { rule: TypeRule; labelOf: LabelOf }) {
    const t = useTranslation();
    const { key, names } = sentenceOf(rule);
    const bold = (property: string) => <strong className="font-semibold">{labelOf(property)}</strong>;
    const joined = (properties: string[], word: string): ReactNode =>
        properties.map((property, index) => (
            <Fragment key={property}>
                {index > 0 && (index === properties.length - 1 ? ` ${word} ` : ', ')}
                {bold(property)}
            </Fragment>
        ));
    const values = Object.entries(names).map(([name, properties]) => [
        name,
        joined(properties, t(name === 'any' ? 'common.or' : 'common.and')),
    ]);

    return t.rich(key, {
        ...Object.fromEntries(values),
        ...(rule.rule === 'required_when'
            ? { condition: t.rich(`type_rules.${rule.is}_sentence`, { name: bold(rule.property) }) }
            : {}),
    });
}
