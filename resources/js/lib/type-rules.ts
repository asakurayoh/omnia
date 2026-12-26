import type { TranslationKey } from '@/lib/i18n';
import type { StoredValues } from '@/lib/item-values';
import { slugsByKey } from '@/lib/slug';
import type { Property, PropertyKind, RuleCondition, TypeRule } from '@/types';

/**
 * What the properties of a type require of each other. `src/models/type_rules.rs` applies the same rules on the server;
 * both are tested against `tests/fixtures/type-rules.json`. A type names its properties by id, and a form by the key of
 * their row, which is the id once saved.
 */

/** A rule in a form: `key` tells it apart. */
export type RuleDraft = TypeRule & { key: string };

type RuleProperty = Pick<Property, 'kind'> & { key: string };

/** The server's cap. */
export const maxRules = 100;

/** Whether a property of this kind can be in a rule, as `PropertyKind::fits_type_rule` in `src/models/property.rs`. */
export function fitsTypeRule(kind: PropertyKind): boolean {
    switch (kind) {
        case 'text':
        case 'long_text':
        case 'number':
        case 'boolean':
        case 'date':
        case 'url':
        case 'entity':
        case 'gallery':
            return true;
        case 'item':
            return false;
    }
}

/** What a property of this kind can have for another one to be required. */
export function conditionsOf(kind: PropertyKind | undefined): RuleCondition[] {
    if (!kind || !fitsTypeRule(kind)) return [];

    return kind === 'boolean' ? ['filled', 'empty', 'yes', 'no'] : ['filled', 'empty'];
}

/** Whether a property of this kind can be among those of the rule, apart from its condition. */
function fits(rule: TypeRule['rule'], kind: PropertyKind): boolean {
    return rule === 'in_order' ? kind === 'number' : fitsTypeRule(kind);
}

/** The properties that a rule can have, apart from its condition. */
export function choicesOf<T extends RuleProperty>(rule: TypeRule['rule'], properties: T[]): T[] {
    return properties.filter(({ kind }) => fits(rule, kind));
}

/** Every property of a rule, that of its condition included. */
export function propertiesOf(rule: TypeRule): string[] {
    return rule.rule === 'required_when' ? [rule.property, ...rule.properties] : rule.properties;
}

/** Why it can't be a rule with the properties that it has, if so. */
export function refusalOfRule({ rule, properties }: Pick<TypeRule, 'rule' | 'properties'>): TranslationKey | undefined {
    switch (rule) {
        case 'in_order':
            return new Set(properties).size === 2 ? undefined : 'errors.rule_two_numbers';
        case 'at_least_one':
        case 'at_most_one':
            return properties.length < 2 ? 'errors.rule_two_properties' : undefined;
        case 'required_when':
            return properties.length === 0 ? 'errors.rule_one_property' : undefined;
    }
}

/** Whether both ask for the same thing: only the order of two numbers matters. */
export function isSameRule(a: TypeRule, b: TypeRule): boolean {
    if (a.rule !== b.rule || a.properties.length !== b.properties.length) return false;
    if (a.rule === 'in_order') return a.properties.every((property, index) => property === b.properties[index]);
    const isSameCondition =
        a.rule !== 'required_when' || b.rule !== 'required_when' || (a.property === b.property && a.is === b.is);

    return isSameCondition && a.properties.every((property) => b.properties.includes(property));
}

/** The rules of a type, ready to edit in a form. */
export function ruleDrafts(rules: TypeRule[] | null): RuleDraft[] {
    return (rules ?? []).map((rule, index) => ({ ...rule, key: String(index) }));
}

/** The rules as the server expects them, their properties by slug. */
export function ruleFields(rules: TypeRule[], properties: { key: string; slug: string }[]): object[] {
    const slugs = slugsByKey(properties);
    const slugOf = (key: string) => slugs.get(key) ?? key;

    return rules.map((rule) => ({
        rule: rule.rule,
        ...(rule.rule === 'required_when' ? { property: slugOf(rule.property), is: rule.is } : {}),
        properties: rule.properties.map(slugOf),
    }));
}

/** The rules once each has only the properties that `keeps`, without those that can't do without the others. */
function pruned<T extends TypeRule>(
    rules: T[],
    keepsCondition: (property: string, is: RuleCondition) => boolean,
    keeps: (property: string, rule: TypeRule['rule']) => boolean,
): T[] {
    const kept: T[] = [];
    for (const rule of rules) {
        if (rule.rule === 'required_when' && !keepsCondition(rule.property, rule.is)) continue;
        const properties = rule.properties.filter((property) => keeps(property, rule.rule));
        const left = properties.length === rule.properties.length ? rule : { ...rule, properties };
        if (!refusalOfRule(left) && !kept.some((other) => isSameRule(other, left))) kept.push(left);
    }

    return kept;
}

/**
 * The rules without the properties that are gone or whose kind no longer fits, as saving leaves them: `keeping` in
 * `src/models/type_rules.rs`.
 */
export function keptRules<T extends TypeRule>(rules: T[], properties: RuleProperty[]): T[] {
    const kinds = new Map(properties.map(({ key, kind }) => [key, kind]));

    return pruned(
        rules,
        (property, is) => conditionsOf(kinds.get(property)).includes(is),
        (property, rule) => {
            const kind = kinds.get(property);

            return !!kind && fits(rule, kind);
        },
    );
}

/** The rules without the properties `gone`, by key. */
export function rulesWithout<T extends TypeRule>(rules: T[], gone: Set<string>): T[] {
    return pruned(
        rules,
        (property) => !gone.has(property),
        (property) => !gone.has(property),
    );
}

/** What saving `kept` instead of `rules` changes: each rule that goes, or that loses the properties `lost`. */
export function lostRules(rules: RuleDraft[], kept: RuleDraft[]): { rule: RuleDraft; lost?: string[] }[] {
    return rules.flatMap((rule) => {
        const left = kept.find(({ key }) => key === rule.key);
        if (!left) return [{ rule }];
        const lost = rule.properties.filter((property) => !left.properties.includes(property));

        return lost.length > 0 ? [{ rule, lost }] : [];
    });
}

function isMet(is: RuleCondition, value: StoredValues[string] | undefined, isFilled: boolean): boolean {
    switch (is) {
        case 'filled':
            return isFilled;
        case 'empty':
            return !isFilled;
        case 'yes':
            return value === true;
        case 'no':
            return value === false;
    }
}

function isBroken(rule: TypeRule, values: StoredValues, isFilled: (property: string) => boolean): boolean {
    const filled = rule.properties.filter(isFilled).length;
    switch (rule.rule) {
        case 'at_least_one':
            return filled === 0;
        case 'at_most_one':
            return filled > 1;
        case 'required_when':
            return isMet(rule.is, values[rule.property], isFilled(rule.property)) && filled < rule.properties.length;
        case 'in_order': {
            const [first, second] = rule.properties.map((property) => values[property]);

            return Number.isSafeInteger(first) && Number.isSafeInteger(second) && Number(first) > Number(second);
        }
    }
}

type LabelledProperty = Pick<Property, 'id' | 'label' | 'required'>;

function labelsOf(properties: Pick<Property, 'id' | 'label'>[]): (id: string) => string {
    const labels = new Map(properties.map(({ id, label }) => [id, label]));

    return (id) => labels.get(id) ?? '';
}

/** A message with its parameters, as the server writes it: `t.message` joins those of the same name. */
function withParams(key: TranslationKey, params: [string, string][]): string {
    return `${key}?${new URLSearchParams(params)}`;
}

function requiredWhenError(rule: Extract<TypeRule, { rule: 'required_when' }>, labelOf: (id: string) => string) {
    return withParams(`errors.required_when_${rule.is}`, [['name', labelOf(rule.property)]]);
}

/**
 * The errors of the values that a form is about to send, empty ones as `null`, keyed like the server's: a property to
 * fill in under `values.<property id>`, a rule that ties several fields together under `rules.<position>`. A field in
 * `unreadable` has a text, though not one with a value.
 */
export function typeRuleErrors(
    rules: TypeRule[] | null,
    properties: LabelledProperty[],
    values: StoredValues,
    unreadable: (property: string) => boolean = () => false,
): Record<string, string> {
    const labelOf = labelsOf(properties);
    const isRequired = new Set(properties.filter(({ required }) => required).map(({ id }) => id));
    const isFilled = (id: string) => (values[id] ?? null) !== null || unreadable(id);
    const errors: Record<string, string> = {};

    for (const [position, rule] of (rules ?? []).entries()) {
        if (!isBroken(rule, values, isFilled)) continue;
        const labels = rule.properties.map(labelOf);
        switch (rule.rule) {
            case 'required_when':
                for (const id of rule.properties) {
                    if (!isFilled(id) && !isRequired.has(id))
                        errors[`values.${id}`] ??= requiredWhenError(rule, labelOf);
                }
                break;
            case 'at_least_one':
                errors[`rules.${position}`] = withParams(
                    'errors.at_least_one',
                    labels.map((label) => ['any', label]),
                );
                break;
            case 'at_most_one':
                errors[`rules.${position}`] = withParams(
                    'errors.at_most_one',
                    labels.map((label) => ['names', label]),
                );
                break;
            case 'in_order':
                errors[`rules.${position}`] = withParams('errors.in_order', [
                    ['first', labels[0]],
                    ['second', labels[1]],
                ]);
                break;
        }
    }

    return errors;
}

/** The properties that the rules require with these values: the fields that get the `*` for now. */
export function requiredByRules(rules: TypeRule[] | null, values: StoredValues): Set<string> {
    const isFilled = (id: string) => (values[id] ?? null) !== null;

    return new Set(
        (rules ?? []).flatMap((rule) => {
            const isRequiring =
                rule.rule === 'at_least_one'
                    ? isBroken(rule, values, isFilled)
                    : rule.rule === 'required_when' && isMet(rule.is, values[rule.property], isFilled(rule.property));

            return isRequiring ? rule.properties : [];
        }),
    );
}

/** The errors, by field, that a change of `property` clears besides its own: those of the rules that it's in. */
export function ruleErrorsClearedBy(
    property: string,
    rules: TypeRule[] | null,
    properties: LabelledProperty[],
    errors: Record<string, string | undefined>,
): string[] {
    const labelOf = labelsOf(properties);

    return (rules ?? []).flatMap((rule, position) => {
        if (!propertiesOf(rule).includes(property)) return [];
        if (rule.rule !== 'required_when') return errors[`rules.${position}`] ? [`rules.${position}`] : [];
        // Another rule, or the field itself, can have put the error there.
        const message = requiredWhenError(rule, labelOf);

        return rule.properties.map((id) => `values.${id}`).filter((field) => errors[field] === message);
    });
}

/** The fields of the rules broken, by property: the errors, by field, of the rules that turn each one red. */
export function ruleErrorsOf(
    property: string,
    rules: TypeRule[] | null,
    errors: Record<string, string | undefined>,
): string[] {
    return (rules ?? []).flatMap((rule, position) =>
        errors[`rules.${position}`] && rule.properties.includes(property) ? [`rules.${position}`] : [],
    );
}

/**
 * The `rules` of a form once the list that shows the `kept` ones has `changed` them. Those that saving takes out, and
 * what it takes out of the others, stay: the form still says so, and a shared property that comes back finds them.
 */
export function withChangedRules(rules: RuleDraft[], kept: RuleDraft[], changed: RuleDraft[]): RuleDraft[] {
    const known = new Set(rules.map(({ key }) => key));
    const edited = rules.flatMap((rule) => {
        const shown = kept.find(({ key }) => key === rule.key);
        if (!shown) return [rule];
        const now = changed.find(({ key }) => key === rule.key);
        if (!now) return [];

        return [now === shown ? rule : now];
    });

    return [...edited, ...changed.filter(({ key }) => !known.has(key))];
}
