import { AlignLeftIcon, GlobeIcon, HashIcon, LinkIcon, type LucideIcon, ToggleRightIcon, TypeIcon } from 'lucide-react';
import { type FormEvent, useState } from 'react';

import { FormDialogBody, FormDialogContent, FormDialogFooter } from '@/components/form-dialog';
import { RulesFields } from '@/components/types/rules-fields';
import { useTypeFamily } from '@/components/types/type-family';
import { isSlug } from '@/components/types/type-name-fields';
import { FieldHelp } from '@/components/field-help';
import { type Refusal, RefusalDialog } from '@/components/refusal-dialog';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Dialog, DialogClose } from '@/components/ui/dialog';
import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useClearChangedErrors } from '@/hooks/use-form';
import { useShake } from '@/hooks/use-shake';
import { type TranslationKey, useTranslation } from '@/lib/i18n';
import { isUnreadable } from '@/lib/inputs';
import { type LimitName, type RulesDraft, rulesDraftOf, rulesErrors, rulesOf, sameRules } from '@/lib/property-rules';
import { slug } from '@/lib/slug';
import { bodyContainer } from '@/lib/utils';
import type { LinkValue, LinkValueKind, PropertyDraft, PropertyKind } from '@/types';

type KindOption<T extends PropertyKind = PropertyKind> = {
    kind: T;
    icon: LucideIcon;
    label: TranslationKey;
    hint: TranslationKey;
};

export const propertyKinds: KindOption[] = [
    { kind: 'text', icon: TypeIcon, label: 'properties.kind_text', hint: 'properties.kind_text_hint' },
    {
        kind: 'long_text',
        icon: AlignLeftIcon,
        label: 'properties.kind_long_text',
        hint: 'properties.kind_long_text_hint',
    },
    { kind: 'number', icon: HashIcon, label: 'properties.kind_number', hint: 'properties.kind_number_hint' },
    { kind: 'boolean', icon: ToggleRightIcon, label: 'properties.kind_boolean', hint: 'properties.kind_boolean_hint' },
    { kind: 'url', icon: GlobeIcon, label: 'properties.kind_url', hint: 'properties.kind_url_hint' },
    { kind: 'entity', icon: LinkIcon, label: 'properties.kind_entity', hint: 'properties.kind_entity_hint' },
];

/** What can be associated with an entity: anything but a long text or a web address. */
const linkValueKinds = propertyKinds.filter(
    (option): option is KindOption<LinkValueKind> => option.kind !== 'long_text' && option.kind !== 'url',
);

/** The kind's option, its icon and its label. */
export function kindOf(kind: PropertyKind | undefined) {
    return propertyKinds.find((option) => option.kind === kind) ?? propertyKinds[0];
}

type Props = {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    /** The property to edit, or null to add one. */
    property: PropertyDraft | null;
    /** The slugs of the type's other properties. */
    takenSlugs: string[];
    /** Why the property can't be saved as it is, if the header of its type or its items prevent it. */
    refuse?: (property: PropertyDraft) => Refusal | undefined;
    onSubmit: (property: PropertyDraft) => void;
};

/** Adds or edits one property, over the dialog of its type. */
export function PropertyDialog({ open, onOpenChange, property, takenSlugs, refuse, onSubmit }: Props) {
    const t = useTranslation();

    return (
        // Rendered at the end of the body, so its form isn't nested in the type's form.
        <Dialog open={open} onOpenChange={onOpenChange} container={bodyContainer()}>
            <FormDialogContent title={property ? t('properties.edit_title') : t('properties.add_title')}>
                <PropertyForm
                    key={property?.key ?? 'new'}
                    property={property}
                    takenSlugs={takenSlugs}
                    refuse={refuse}
                    onSubmit={(submitted) => {
                        onSubmit(submitted);
                        onOpenChange(false);
                    }}
                />
            </FormDialogContent>
        </Dialog>
    );
}

type Errors = Partial<
    Record<'label' | 'slug' | 'entity_type_id' | 'link_value.label' | 'link_value.entity_type_id', TranslationKey> &
        Record<`${RulesPath}.${LimitName}`, string>
>;

/** Where the rules of a property, and those of the value it associates with each entity, are in the form. */
type RulesPath = 'rules' | 'link_value.rules';

const rulesIds = { rules: 'property', 'link_value.rules': 'property-link-value' } as const satisfies Record<
    RulesPath,
    string
>;

const noLinkValue: LinkValue = { label: '', kind: 'text', entity_type_id: null, required: false };

function PropertyForm({
    property,
    takenSlugs,
    refuse,
    onSubmit,
}: {
    property: PropertyDraft | null;
    takenSlugs: string[];
    refuse?: (property: PropertyDraft) => Refusal | undefined;
    onSubmit: (property: PropertyDraft) => void;
}) {
    const t = useTranslation();
    const { links } = useTypeFamily();
    const { shake, ...shaking } = useShake();
    const [label, setLabel] = useState(property?.label ?? '');
    const [slugText, setSlugText] = useState(property?.slug ?? '');
    const [slugEdited, setSlugEdited] = useState(!!property);
    const [kind, setKind] = useState<PropertyKind>(property?.kind ?? 'text');
    const [required, setRequired] = useState(property?.required ?? false);
    const [entityType, setEntityType] = useState(property?.entity_type_id ?? null);
    const [multiple, setMultiple] = useState(property?.multiple ?? false);
    const [associates, setAssociates] = useState(!!property?.link_value);
    const [linkValue, setLinkValue] = useState(property?.link_value ?? noLinkValue);
    const [rules, setRules] = useState(rulesDraftOf(property?.rules));
    const [linkRules, setLinkRules] = useState(rulesDraftOf(property?.link_value?.rules));
    const [errors, setErrors] = useState<Errors>({});
    const [refusal, setRefusal] = useState<Refusal | null>(null);
    const clearErrors = (fields: string[]) =>
        setErrors((shown) => Object.fromEntries(Object.entries(shown).filter(([field]) => !fields.includes(field))));
    useClearChangedErrors(
        {
            label,
            slug: slugText,
            entity_type_id: entityType,
            rules,
            link_value: { ...linkValue, rules: linkRules },
        },
        errors,
        clearErrors,
    );
    const isEntity = kind === 'entity';
    // Only item types have properties that link to entities.
    const kinds = propertyKinds.filter((option) => option.kind !== 'entity' || links);
    const linkFields = links && {
        entity_type_id: isEntity ? entityType : null,
        multiple: isEntity && multiple,
        link_value:
            isEntity && multiple && associates
                ? {
                      ...linkValue,
                      label: linkValue.label.trim(),
                      entity_type_id: linkValue.kind === 'entity' ? linkValue.entity_type_id : null,
                      rules: rulesOf(linkValue.kind, linkRules),
                  }
                : null,
    };
    const unchanged =
        !!property &&
        label.trim() === property.label &&
        slugText === property.slug &&
        kind === property.kind &&
        required === property.required &&
        sameRules(rulesOf(kind, rules), property.rules) &&
        (linkFields?.entity_type_id ?? null) === (property.entity_type_id ?? null) &&
        (linkFields?.multiple ?? false) === (property.multiple ?? false) &&
        sameLinkValue(linkFields?.link_value, property.link_value);

    const submit = (event: FormEvent<HTMLFormElement>) => {
        event.preventDefault();
        // The dialog sits inside the type's form in the React tree, where the submit event would bubble up to.
        event.stopPropagation();

        const found: Errors = {};
        if (!label.trim()) found.label = 'errors.required';
        if (!slugText) found.slug = 'errors.required';
        else if (!isSlug(slugText)) found.slug = 'errors.slug_format';
        else if (takenSlugs.includes(slugText)) found.slug = 'errors.slug_taken';

        if (isEntity && !entityType) found.entity_type_id = 'errors.required';
        const associated = linkFields?.link_value;
        if (associated && !associated.label) found['link_value.label'] = 'errors.required';
        if (associated?.kind === 'entity' && !associated.entity_type_id) {
            found['link_value.entity_type_id'] = 'errors.required';
        }

        const inputs = event.currentTarget.elements;
        const checkRules = (path: RulesPath, checked: PropertyKind, draft: RulesDraft) => {
            const refused = rulesErrors(checked, draft, (name) => isUnreadable(inputs, `${rulesIds[path]}-${name}`));
            for (const [name, error] of Object.entries(refused)) found[`${path}.${name as LimitName}`] = error;
        };
        checkRules('rules', kind, rules);
        if (associated) checkRules('link_value.rules', associated.kind, linkRules);

        const submitted = {
            id: property?.id,
            key: property?.key ?? crypto.randomUUID(),
            label: label.trim(),
            slug: slugText,
            kind,
            required,
            rules: rulesOf(kind, rules),
            ...linkFields,
        };
        setErrors(found);
        if (Object.keys(found).length > 0) {
            shake();
            return;
        }

        const refused = refuse?.(submitted);
        if (refused) {
            setRefusal(refused);
            return;
        }

        onSubmit(submitted);
    };

    return (
        <>
            <form onSubmit={submit} noValidate className="flex min-h-0 flex-1 flex-col">
                <FormDialogBody>
                    <FieldGroup>
                        <Field data-invalid={!!errors.label}>
                            <FieldLabel htmlFor="property-label">{t('properties.label')}</FieldLabel>
                            <Input
                                id="property-label"
                                value={label}
                                onChange={(event) => {
                                    setLabel(event.target.value);
                                    if (!slugEdited) setSlugText(slug(event.target.value));
                                }}
                                autoComplete="off"
                                autoFocus
                                aria-invalid={!!errors.label}
                            />
                            <FieldError>{errors.label && t(errors.label)}</FieldError>
                        </Field>
                        <Field data-invalid={!!errors.slug}>
                            <div className="flex items-center gap-1.5">
                                <FieldLabel htmlFor="property-slug">{t('types.slug')}</FieldLabel>
                                <FieldHelp label={t('common.help')}>{t('properties.slug_description')}</FieldHelp>
                            </div>
                            <Input
                                id="property-slug"
                                value={slugText}
                                onChange={(event) => {
                                    setSlugText(event.target.value);
                                    setSlugEdited(event.target.value !== '');
                                }}
                                autoComplete="off"
                                spellCheck={false}
                                className="font-mono"
                                aria-invalid={!!errors.slug}
                            />
                            <FieldError>{errors.slug && t(errors.slug)}</FieldError>
                        </Field>
                        <KindField
                            id="property-kind"
                            label={t('properties.kind')}
                            kinds={kinds}
                            value={kind}
                            onChange={setKind}
                        />
                        <RulesFields
                            id={rulesIds.rules}
                            kind={kind}
                            value={rules}
                            onChange={setRules}
                            errorOf={(name) => errors[`rules.${name}`]}
                            onEdit={(name) => clearErrors([`rules.${name}`])}
                        />
                        {isEntity && (
                            <>
                                <EntityTypeField
                                    id="property-entity-type"
                                    value={entityType}
                                    onChange={setEntityType}
                                    error={errors.entity_type_id}
                                />
                                <Field orientation="horizontal">
                                    <Checkbox
                                        id="property-multiple"
                                        checked={multiple}
                                        onCheckedChange={(checked) => setMultiple(checked === true)}
                                    />
                                    <FieldLabel htmlFor="property-multiple">{t('properties.multiple')}</FieldLabel>
                                </Field>
                                {multiple && (
                                    <LinkValueFields
                                        value={linkValue}
                                        onChange={setLinkValue}
                                        associated={associates}
                                        onAssociatedChange={setAssociates}
                                        rules={linkRules}
                                        onRulesChange={setLinkRules}
                                        errors={errors}
                                        clearErrors={clearErrors}
                                    />
                                )}
                            </>
                        )}
                        <Field orientation="horizontal">
                            <Checkbox
                                id="property-required"
                                checked={required}
                                onCheckedChange={(checked) => setRequired(checked === true)}
                            />
                            <FieldLabel htmlFor="property-required">{t('properties.required')}</FieldLabel>
                        </Field>
                    </FieldGroup>
                </FormDialogBody>
                <FormDialogFooter>
                    <Button
                        type="submit"
                        disabled={unchanged}
                        className={shaking.className}
                        onAnimationEnd={shaking.onAnimationEnd}
                    >
                        {property ? t('common.save') : t('common.add')}
                    </Button>
                    <DialogClose render={<Button type="button" variant="outline" />}>{t('common.cancel')}</DialogClose>
                </FormDialogFooter>
            </form>
            <RefusalDialog refusal={refusal} onClose={() => setRefusal(null)} />
        </>
    );
}

function sameLinkValue(a: LinkValue | null | undefined, b: LinkValue | null | undefined): boolean {
    if (!a || !b) return !a && !b;

    return (
        a.label === b.label &&
        a.kind === b.kind &&
        a.entity_type_id === b.entity_type_id &&
        a.required === b.required &&
        sameRules(a.rules, b.rules)
    );
}

/** Whether a property associates a value with each of its entities, like the role of each actor, and which one. */
function LinkValueFields({
    value,
    onChange,
    associated,
    onAssociatedChange,
    rules,
    onRulesChange,
    errors,
    clearErrors,
}: {
    value: LinkValue;
    onChange: (value: LinkValue) => void;
    associated: boolean;
    onAssociatedChange: (associated: boolean) => void;
    rules: RulesDraft;
    onRulesChange: (rules: RulesDraft) => void;
    errors: Errors;
    clearErrors: (fields: string[]) => void;
}) {
    const t = useTranslation();
    const labelError = errors['link_value.label'];

    return (
        <div className="flex flex-col gap-3">
            <Field orientation="horizontal">
                <Checkbox
                    id="property-link-value"
                    checked={associated}
                    onCheckedChange={(checked) => onAssociatedChange(checked === true)}
                />
                <FieldLabel htmlFor="property-link-value">{t('properties.link_value')}</FieldLabel>
                <FieldHelp label={t('common.help')}>{t('properties.link_value_description')}</FieldHelp>
            </Field>
            {associated && (
                <div className="ml-2 flex flex-col gap-4 border-l pl-4">
                    <div className="grid items-start gap-4 sm:grid-cols-2">
                        <Field data-invalid={!!labelError}>
                            <FieldLabel htmlFor="property-link-value-label">
                                {t('properties.link_value_label')}
                            </FieldLabel>
                            <Input
                                id="property-link-value-label"
                                value={value.label}
                                onChange={(event) => onChange({ ...value, label: event.target.value })}
                                autoComplete="off"
                                aria-invalid={!!labelError}
                            />
                            <FieldError>{labelError && t(labelError)}</FieldError>
                        </Field>
                        <KindField<LinkValueKind>
                            id="property-link-value-kind"
                            label={t('properties.link_value_kind')}
                            kinds={linkValueKinds}
                            value={value.kind}
                            onChange={(kind) => onChange({ ...value, kind })}
                            withoutHints
                        />
                    </div>
                    {value.kind === 'entity' && (
                        <EntityTypeField
                            id="property-link-value-entity-type"
                            value={value.entity_type_id}
                            onChange={(entityType) => onChange({ ...value, entity_type_id: entityType })}
                            error={errors['link_value.entity_type_id']}
                        />
                    )}
                    <RulesFields
                        id={rulesIds['link_value.rules']}
                        kind={value.kind}
                        value={rules}
                        onChange={onRulesChange}
                        errorOf={(name) => errors[`link_value.rules.${name}`]}
                        onEdit={(name) => clearErrors([`link_value.rules.${name}`])}
                    />
                    <Field orientation="horizontal">
                        <Checkbox
                            id="property-link-value-required"
                            checked={value.required}
                            onCheckedChange={(checked) => onChange({ ...value, required: checked === true })}
                        />
                        <FieldLabel htmlFor="property-link-value-required">
                            {t('properties.link_value_required')}
                        </FieldLabel>
                    </Field>
                </div>
            )}
        </div>
    );
}

/** The kind of a property, or of the value it associates with each entity, whose narrower list shows no hint. */
function KindField<T extends PropertyKind>({
    id,
    label,
    kinds,
    value,
    onChange,
    withoutHints = false,
}: {
    id: string;
    label: string;
    kinds: KindOption<T>[];
    value: T;
    onChange: (kind: T) => void;
    withoutHints?: boolean;
}) {
    const t = useTranslation();
    const { links } = useTypeFamily();

    return (
        <Field>
            <FieldLabel id={id}>{label}</FieldLabel>
            <Select<T>
                value={value}
                onValueChange={(kind) => {
                    if (kind) onChange(kind);
                }}
                items={kinds.map(({ kind, label: kindLabel }) => ({ value: kind, label: t(kindLabel) }))}
            >
                <SelectTrigger aria-labelledby={id} className="w-full">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>
                    {kinds.map(({ kind, icon: Icon, label: kindLabel, hint }) => {
                        const impossible = kind === 'entity' && !links?.entityTypes.length;

                        return (
                            <SelectItem key={kind} value={kind} disabled={impossible}>
                                <Icon />
                                <span>{t(kindLabel)}</span>
                                {!withoutHints && (
                                    <span className="text-muted-foreground text-xs">
                                        {t(impossible ? 'properties.kind_entity_none_hint' : hint)}
                                    </span>
                                )}
                            </SelectItem>
                        );
                    })}
                </SelectContent>
            </Select>
        </Field>
    );
}

function EntityTypeField({
    id,
    value,
    onChange,
    error,
}: {
    id: string;
    value: string | null;
    onChange: (entityType: string | null) => void;
    error: TranslationKey | undefined;
}) {
    const t = useTranslation();
    const { links } = useTypeFamily();
    const entityTypes = links?.entityTypes ?? [];

    return (
        <Field data-invalid={!!error}>
            <FieldLabel id={id}>{t('properties.entity_type')}</FieldLabel>
            <Select<string>
                value={value}
                onValueChange={onChange}
                items={entityTypes.map((type) => ({ value: type.id, label: type.plural }))}
            >
                <SelectTrigger aria-labelledby={id} aria-invalid={!!error} className="w-full">
                    <SelectValue placeholder={t('properties.entity_type_placeholder')} />
                </SelectTrigger>
                <SelectContent>
                    {entityTypes.map((type) => (
                        <SelectItem key={type.id} value={type.id}>
                            {type.plural}
                        </SelectItem>
                    ))}
                </SelectContent>
            </Select>
            <FieldError>{error && t(error)}</FieldError>
        </Field>
    );
}
