import { type ComponentProps, type FormEvent, useId, useState } from 'react';

import { FormDialogBody, FormDialogContent, FormDialogFooter } from '@/components/form-dialog';
import { ruleKinds, RuleSentence } from '@/components/types/rule-sentence';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Dialog, DialogClose } from '@/components/ui/dialog';
import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useClearChangedErrors } from '@/hooks/use-form';
import { useShake } from '@/hooks/use-shake';
import { type TranslationKey, useTranslation } from '@/lib/i18n';
import { choicesOf, conditionsOf, isSameRule, refusalOfRule, type RuleDraft } from '@/lib/type-rules';
import { bodyContainer } from '@/lib/utils';
import type { PropertyDraft, RuleCondition, TypeRule } from '@/types';

type Props = {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    /** The rule to edit, or null to add one. */
    rule: RuleDraft | null;
    /** The other rules of the type: no two ask for the same thing. */
    others: TypeRule[];
    properties: PropertyDraft[];
    onSubmit: (rule: RuleDraft) => void;
    /** Where the focus goes once it closes, when it isn't what opened it. */
    finalFocus?: ComponentProps<typeof FormDialogContent>['finalFocus'];
};

/** Adds or edits one rule, over the list of those of its type, whose form saves it. */
export function RuleDialog({ open, onOpenChange, rule, onSubmit, finalFocus, ...props }: Props) {
    const t = useTranslation();

    return (
        <Dialog open={open} onOpenChange={onOpenChange} container={bodyContainer()}>
            <FormDialogContent
                title={t(rule ? 'type_rules.edit_title' : 'type_rules.add_title')}
                finalFocus={finalFocus}
            >
                <RuleForm
                    key={rule?.key ?? 'new'}
                    rule={rule}
                    onSubmit={(submitted) => {
                        onSubmit(submitted);
                        onOpenChange(false);
                    }}
                    {...props}
                />
            </FormDialogContent>
        </Dialog>
    );
}

type Errors = Partial<Record<'property' | 'properties' | 'first' | 'second' | 'rule', TranslationKey>>;

function RuleForm({ rule, others, properties, onSubmit }: Omit<Props, 'open' | 'onOpenChange' | 'finalFocus'>) {
    const t = useTranslation();
    const { shake, ...shaking } = useShake();
    const [kind, setKind] = useState<TypeRule['rule']>(rule?.rule ?? 'at_least_one');
    const [chosen, setChosen] = useState<string[]>(rule && rule.rule !== 'in_order' ? rule.properties : []);
    const [property, setProperty] = useState(rule?.rule === 'required_when' ? rule.property : null);
    const [is, setIs] = useState<RuleCondition>(rule?.rule === 'required_when' ? rule.is : 'filled');
    const [numbers, setNumbers] = useState<(string | null)[]>(
        rule?.rule === 'in_order' ? rule.properties : [null, null],
    );
    const [errors, setErrors] = useState<Errors>({});
    const [first, second] = numbers;
    // What another rule had is kept while this one is chosen, like the property of the condition.
    const offered = choicesOf(kind, properties).filter(({ key }) => kind !== 'required_when' || key !== property);
    const checked = offered.map(({ key }) => key).filter((key) => chosen.includes(key));
    const canOrder = choicesOf('in_order', properties).length > 1;

    /** The rule as it is so far, once its sentence has every name that it needs. */
    const draft = ((): TypeRule | null => {
        if (kind === 'in_order') return first && second ? { rule: kind, properties: [first, second] } : null;
        if (checked.length === 0) return null;
        if (kind !== 'required_when') return { rule: kind, properties: checked };

        return property ? { rule: kind, property, is, properties: checked } : null;
    })();
    const unchanged = !!rule && !!draft && isSameRule(rule, draft);

    useClearChangedErrors({ property, properties: [checked, kind], first, second, rule: draft }, errors, (fields) =>
        setErrors((shown) => Object.fromEntries(Object.entries(shown).filter(([field]) => !fields.includes(field)))),
    );

    const submit = (event: FormEvent<HTMLFormElement>) => {
        event.preventDefault();
        // The dialog sits inside the type's form in the React tree, where the submit event would bubble up to.
        event.stopPropagation();

        const found: Errors = {};
        if (kind === 'in_order') {
            if (!first) found.first = 'errors.required';
            if (!second) found.second = 'errors.required';
            if (draft) found.second = refusalOfRule(draft);
        } else {
            if (kind === 'required_when' && !property) found.property = 'errors.required';
            found.properties = refusalOfRule({ rule: kind, properties: checked });
        }
        if (draft && others.some((other) => isSameRule(other, draft))) found.rule = 'errors.rule_exists';
        setErrors(found);
        if (!draft || Object.values(found).some(Boolean)) {
            shake();
            return;
        }

        onSubmit({ ...draft, key: rule?.key ?? crypto.randomUUID() });
    };

    const { icon: Icon } = ruleKinds.find((option) => option.rule === kind)!;

    return (
        <form onSubmit={submit} noValidate className="flex min-h-0 flex-1 flex-col">
            <FormDialogBody>
                <FieldGroup>
                    <RuleKindField value={kind} onChange={setKind} canOrder={canOrder} />
                    {kind === 'required_when' && (
                        <div className="grid items-start gap-x-4 gap-y-7 sm:grid-cols-2">
                            <PropertyField
                                label={t('type_rules.when')}
                                value={property}
                                onChange={(key) => {
                                    setProperty(key);
                                    const conditions = conditionsOf(properties.find((one) => one.key === key)?.kind);
                                    if (!conditions.includes(is)) setIs('filled');
                                }}
                                choices={choicesOf(kind, properties)}
                                error={t.message(errors.property)}
                            />
                            <ConditionField
                                value={is}
                                onChange={setIs}
                                conditions={conditionsOf(
                                    properties.find(({ key }) => key === property)?.kind ?? 'text',
                                )}
                            />
                        </div>
                    )}
                    {kind === 'in_order' ? (
                        <div className="grid items-start gap-x-4 gap-y-7 sm:grid-cols-2">
                            <PropertyField
                                label={t('type_rules.first')}
                                value={first}
                                onChange={(key) => setNumbers([key, second])}
                                choices={choicesOf(kind, properties)}
                                error={t.message(errors.first)}
                            />
                            <PropertyField
                                label={t('type_rules.second')}
                                value={second}
                                onChange={(key) => setNumbers([first, key])}
                                choices={choicesOf(kind, properties)}
                                error={t.message(errors.second)}
                            />
                        </div>
                    ) : (
                        <PropertiesField
                            label={t(
                                kind === 'required_when' ? 'type_rules.required_properties' : 'type_rules.properties',
                            )}
                            value={checked}
                            onChange={(key, isChecked) =>
                                setChosen((keys) =>
                                    isChecked ? [...keys, key] : keys.filter((other) => other !== key),
                                )
                            }
                            choices={offered}
                            error={t.message(errors.properties)}
                        />
                    )}
                    {draft && (
                        <div className="flex flex-col gap-2">
                            <div className="bg-muted flex items-start gap-3 rounded-lg px-3 py-2.5 text-sm">
                                <Icon className="text-muted-foreground mt-0.5 size-4 shrink-0" />
                                <p aria-live="polite" className="min-w-0 wrap-anywhere">
                                    <RuleSentence
                                        rule={draft}
                                        labelOf={(key) => properties.find((one) => one.key === key)?.label ?? ''}
                                    />
                                </p>
                            </div>
                            <FieldError>{t.message(errors.rule)}</FieldError>
                        </div>
                    )}
                </FieldGroup>
            </FormDialogBody>
            <FormDialogFooter>
                <Button type="submit" disabled={unchanged} {...shaking}>
                    {t(rule ? 'common.save' : 'common.add')}
                </Button>
                <DialogClose render={<Button type="button" variant="outline" />}>{t('common.cancel')}</DialogClose>
            </FormDialogFooter>
        </form>
    );
}

function RuleKindField({
    value,
    onChange,
    canOrder,
}: {
    value: TypeRule['rule'];
    onChange: (rule: TypeRule['rule']) => void;
    /** Whether there are two numbers to put in order. */
    canOrder: boolean;
}) {
    const t = useTranslation();
    const id = useId();

    return (
        <Field>
            <FieldLabel id={id}>{t('type_rules.rule')}</FieldLabel>
            <Select<TypeRule['rule']>
                value={value}
                onValueChange={(rule) => rule && onChange(rule)}
                items={ruleKinds.map(({ rule, label }) => ({ value: rule, label: t(label) }))}
            >
                <SelectTrigger aria-labelledby={id} className="w-full">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>
                    {ruleKinds.map(({ rule, label, hint }) => {
                        const impossible = rule === 'in_order' && !canOrder;

                        return (
                            <SelectItem key={rule} value={rule} disabled={impossible}>
                                <span>{t(label)}</span>
                                <span className="text-muted-foreground text-xs">
                                    {t(impossible ? 'type_rules.in_order_none_hint' : hint)}
                                </span>
                            </SelectItem>
                        );
                    })}
                </SelectContent>
            </Select>
        </Field>
    );
}

function PropertyField({
    label,
    value,
    onChange,
    choices,
    error,
}: {
    label: string;
    value: string | null;
    onChange: (property: string) => void;
    choices: PropertyDraft[];
    error: string | undefined;
}) {
    const t = useTranslation();
    const id = useId();

    return (
        <Field data-invalid={!!error}>
            <FieldLabel id={id} required>
                {label}
            </FieldLabel>
            <Select<string>
                value={value}
                onValueChange={(chosen) => chosen && onChange(chosen)}
                items={choices.map(({ key, label }) => ({ value: key, label }))}
            >
                <SelectTrigger aria-labelledby={id} aria-required aria-invalid={!!error} className="w-full min-w-0">
                    <SelectValue placeholder={t('type_rules.choose')} className="block truncate" />
                </SelectTrigger>
                <SelectContent>
                    {choices.map(({ key, label }) => (
                        <SelectItem key={key} value={key}>
                            {label}
                        </SelectItem>
                    ))}
                </SelectContent>
            </Select>
            <FieldError>{error}</FieldError>
        </Field>
    );
}

function ConditionField({
    value,
    onChange,
    conditions,
}: {
    value: RuleCondition;
    onChange: (condition: RuleCondition) => void;
    conditions: RuleCondition[];
}) {
    const t = useTranslation();
    const id = useId();

    return (
        <Field>
            <FieldLabel id={id}>{t('type_rules.condition')}</FieldLabel>
            <Select<RuleCondition>
                value={value}
                onValueChange={(condition) => condition && onChange(condition)}
                items={conditions.map((condition) => ({ value: condition, label: t(`type_rules.${condition}`) }))}
            >
                <SelectTrigger aria-labelledby={id} className="w-full">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>
                    {conditions.map((condition) => (
                        <SelectItem key={condition} value={condition}>
                            {t(`type_rules.${condition}`)}
                        </SelectItem>
                    ))}
                </SelectContent>
            </Select>
        </Field>
    );
}

/** The properties of a rule, to check. */
function PropertiesField({
    label,
    value,
    onChange,
    choices,
    error,
}: {
    label: string;
    value: string[];
    onChange: (property: string, checked: boolean) => void;
    choices: PropertyDraft[];
    error: string | undefined;
}) {
    const id = useId();

    return (
        <Field data-invalid={!!error} aria-labelledby={id} aria-describedby={error ? `${id}-error` : undefined}>
            <FieldLabel id={id} required>
                {label}
            </FieldLabel>
            <div className="group-data-[invalid=true]/field:border-destructive grid grid-cols-2 gap-x-4 gap-y-3 rounded-lg border p-3">
                {choices.map(({ key, label }) => (
                    <div key={key} className="flex min-w-0 items-start gap-2.5">
                        <Checkbox
                            id={`${id}-${key}`}
                            checked={value.includes(key)}
                            onCheckedChange={(checked) => onChange(key, checked === true)}
                            className="mt-0.5"
                        />
                        <FieldLabel htmlFor={`${id}-${key}`} className="text-foreground min-w-0 font-normal">
                            <span className="min-w-0 wrap-anywhere">{label}</span>
                        </FieldLabel>
                    </div>
                ))}
            </div>
            <FieldError id={`${id}-error`}>{error}</FieldError>
        </Field>
    );
}
