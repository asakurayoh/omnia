import {
    AlignLeftIcon,
    CalendarIcon,
    GlobeIcon,
    HashIcon,
    ImagesIcon,
    InfoIcon,
    LibraryIcon,
    LinkIcon,
    type LucideIcon,
    ToggleRightIcon,
    TypeIcon,
} from 'lucide-react';
import { router } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import { FormDialogBody, FormDialogContent, FormDialogFooter } from '@/components/form-dialog';
import { modeLabels } from '@/components/filters/filter-field';
import { numberFilters } from '@/components/filters/range-fields';
import { DeleteLinkValuesDialog } from '@/components/types/delete-link-values-dialog';
import { precisionRefusal, precisionTitle } from '@/components/types/precision-refusal';
import { ItemTypesField } from '@/components/types/item-types-field';
import { RulesFields } from '@/components/types/rules-fields';
import { SharedPropertyNote } from '@/components/types/shared-property-note';
import { useTypeFamily } from '@/components/types/type-family';
import { isSlug } from '@/components/types/type-name-fields';
import { FieldHelp } from '@/components/field-help';
import { type Refusal, RefusalDialog } from '@/components/refusal-dialog';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Dialog, DialogClose } from '@/components/ui/dialog';
import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useClearChangedErrors } from '@/hooks/use-form';
import { useShake } from '@/hooks/use-shake';
import { fieldChoices } from '@/lib/entity-fields';
import { type TranslationKey, useTranslation } from '@/lib/i18n';
import { isUnreadable } from '@/lib/inputs';
import {
    canBeFilterable,
    canBeSortable,
    filterableByDefault,
    hasRange,
    isFilterable,
    isSortable,
} from '@/lib/property-filters';
import { type LimitName, type RulesDraft, rulesDraftOf, rulesErrors, rulesOf, sameRules } from '@/lib/property-rules';
import { isPrecisionField, type PrecisionField, sharedErrors, type SharedRefusal } from '@/lib/property-errors';
import { propertiesUsing, sharedPartOf, typesLosingDisplay, typesLosingRules } from '@/lib/shared-properties';
import { slug } from '@/lib/slug';
import { bodyContainer } from '@/lib/utils';
import type { LinkedItemTypes, LinkValue, LinkValueKind, NumberFilter, PropertyDraft, PropertyKind } from '@/types';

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
    { kind: 'date', icon: CalendarIcon, label: 'properties.kind_date', hint: 'properties.kind_date_hint' },
    { kind: 'url', icon: GlobeIcon, label: 'properties.kind_url', hint: 'properties.kind_url_hint' },
    { kind: 'entity', icon: LinkIcon, label: 'properties.kind_entity', hint: 'properties.kind_entity_hint' },
    { kind: 'gallery', icon: ImagesIcon, label: 'properties.kind_gallery', hint: 'properties.kind_gallery_hint' },
    { kind: 'item', icon: LibraryIcon, label: 'properties.kind_item', hint: 'properties.kind_item_hint' },
];

/** What can be associated with an entity: anything but a long text, a web address, a gallery or an item. */
const linkValueKinds = propertyKinds.filter(
    (option): option is KindOption<LinkValueKind> =>
        option.kind !== 'long_text' && option.kind !== 'url' && option.kind !== 'gallery' && option.kind !== 'item',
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
    /** The type it belongs to; without one, the dialog is about a shared property alone. */
    typeName?: string;
    /** The slugs of the type's other properties. */
    takenSlugs?: string[];
    /** Why the property can't be saved as it is, if the header of its type or its items prevent it. */
    refuse?: (property: PropertyDraft) => Refusal | undefined;
    /** Receives the property once it's valid, and once saved for what several types share. */
    onSubmit?: (property: PropertyDraft) => void;
};

/**
 * Adds or edits one property, over the dialog of its type, whose form saves it. What is common to the types of a shared
 * one is saved here, at once: only the rest goes to the form.
 */
export function PropertyDialog({ open, onOpenChange, property, typeName, takenSlugs, refuse, onSubmit }: Props) {
    const t = useTranslation();
    const title = property
        ? t(typeName === undefined ? 'shared_properties.edit_title' : 'properties.edit_title')
        : t(typeName === undefined ? 'shared_properties.new' : 'properties.add_title');

    return (
        // Rendered at the end of the body, so its form isn't nested in the type's form.
        <Dialog open={open} onOpenChange={onOpenChange} container={bodyContainer()}>
            <FormDialogContent title={title}>
                <PropertyForm
                    key={property?.key ?? 'new'}
                    property={property}
                    typeName={typeName}
                    takenSlugs={takenSlugs}
                    refuse={refuse}
                    onSubmit={(submitted) => {
                        onSubmit?.(submitted);
                        onOpenChange(false);
                    }}
                />
            </FormDialogContent>
        </Dialog>
    );
}

type Errors = Partial<
    Record<
        | 'label'
        | 'slug'
        | 'entity_type_id'
        | 'linked_item_types'
        | 'other_label'
        | 'link_value.label'
        | 'link_value.entity_type_id'
        | `${RulesPath}.${LimitName}`,
        string
    >
>;

/** Where the rules of a property, and those of the value it associates with each entity, are in the form. */
type RulesPath = 'rules' | 'link_value.rules';

const rulesIds = { rules: 'property', 'link_value.rules': 'property-link-value' } as const satisfies Record<
    RulesPath,
    string
>;

const noLinkValue: LinkValue = { label: '', kind: 'text', entity_type_id: null, required: false };

const refusalTitles: Record<Exclude<SharedRefusal['field'], PrecisionField>, TranslationKey> = {
    kind: 'properties.kind_used_title',
    entity_type_id: 'properties.entity_type_used_title',
    two_way: 'properties.two_way_used_title',
    other_label: 'properties.other_label_used_title',
    linked_item_types: 'properties.linked_types_used_title',
    multiple: 'properties.multiple_used_title',
};

function PropertyForm({
    property,
    typeName,
    takenSlugs = [],
    refuse,
    onSubmit,
}: {
    property: PropertyDraft | null;
    typeName?: string;
    takenSlugs?: string[];
    refuse?: (property: PropertyDraft) => Refusal | undefined;
    onSubmit: (property: PropertyDraft) => void;
}) {
    const t = useTranslation();
    const { links, sharing } = useTypeFamily();
    const { shake, ...shaking } = useShake();
    const [label, setLabel] = useState(property?.label ?? '');
    const [slugText, setSlugText] = useState(property?.slug ?? '');
    const [newKey] = useState(() => crypto.randomUUID());
    const [slugEdited, setSlugEdited] = useState(!!property);
    const [kind, setKind] = useState<PropertyKind>(property?.kind ?? 'text');
    const [required, setRequired] = useState(property?.required ?? false);
    const [share, setShare] = useState(property?.share ?? false);
    const [entityType, setEntityType] = useState(property?.entity_type_id ?? null);
    const [multiple, setMultiple] = useState(property?.multiple ?? false);
    const [itemTypes, setItemTypes] = useState<LinkedItemTypes>(property?.linked_item_types ?? []);
    const [twoWay, setTwoWay] = useState(property?.two_way ?? false);
    const [otherLabel, setOtherLabel] = useState(property?.other_label ?? '');
    const [associates, setAssociates] = useState(!!property?.link_value);
    const [linkValue, setLinkValue] = useState(property?.link_value ?? noLinkValue);
    const [rules, setRules] = useState(rulesDraftOf(property?.rules));
    const [filterable, setFilterable] = useState(property ? isFilterable(property) : filterableByDefault(kind));
    const [filterableEdited, setFilterableEdited] = useState(false);
    const [defaultFilter, setDefaultFilter] = useState<NumberFilter>(property?.default_filter ?? 'exactly');
    const [sortable, setSortable] = useState(property ? isSortable(property) : false);
    const [linkRules, setLinkRules] = useState(rulesDraftOf(property?.link_value?.rules));
    const [errors, setErrors] = useState<Errors>({});
    const [refusal, setRefusal] = useState<Refusal | null>(null);
    const [saving, setSaving] = useState(false);
    /** How many items lose the values associated with their entities, while the dialog asks about it. */
    const [losing, setLosing] = useState<number | null>(null);
    const sharedId = property?.shared_property_id;
    // Someone may have added it since the dialog opened: the page then receives it with the refusal.
    const savedLinkValue = sharing?.properties.find(({ id }) => id === sharedId)?.link_value;
    /** Whether what is common to several types is edited here, and saved at once. */
    const isShared = !!sharedId || typeName === undefined;
    const clearErrors = (fields: string[]) =>
        setErrors((shown) => Object.fromEntries(Object.entries(shown).filter(([field]) => !fields.includes(field))));
    useClearChangedErrors(
        {
            label,
            slug: slugText,
            entity_type_id: entityType,
            linked_item_types: itemTypes,
            other_label: [otherLabel, label],
            rules,
            link_value: { ...linkValue, rules: linkRules },
        },
        errors,
        clearErrors,
    );
    const isEntity = kind === 'entity';
    const isItem = kind === 'item';
    // Kept while it isn't shared, like what other kinds have.
    const isTwoWay = isItem && twoWay && (isShared || share);
    const linkFields = {
        entity_type_id: isEntity ? entityType : null,
        multiple: isTwoWay || ((isEntity || isItem) && multiple),
        linked_item_types: isItem ? itemTypes : null,
        two_way: isTwoWay,
        other_label: (isTwoWay && otherLabel.trim()) || null,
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
    // Kept while another kind is chosen, but only a number or a date has one.
    const default_filter = hasRange(kind) ? defaultFilter : 'exactly';
    // Kept too, while the kind or several entities rule it out.
    const canSort = canBeSortable({ kind, multiple });
    const commonUnchanged =
        !!property &&
        label.trim() === property.label &&
        slugText === property.slug &&
        kind === property.kind &&
        sameRules(rulesOf(kind, rules), property.rules) &&
        (filterable && canBeFilterable(kind)) === isFilterable(property) &&
        default_filter === (property.default_filter ?? 'exactly') &&
        (canSort && sortable) === isSortable(property) &&
        linkFields.entity_type_id === (property.entity_type_id ?? null) &&
        linkFields.multiple === (property.multiple ?? false) &&
        sameItemTypes(linkFields.linked_item_types, property.linked_item_types) &&
        linkFields.two_way === (property.two_way ?? false) &&
        linkFields.other_label === (property.other_label ?? null) &&
        sameLinkValue(linkFields.link_value, property.link_value);
    // The first of a series is the sequel to nothing.
    const isRequired = required && !isTwoWay;
    const unchanged = commonUnchanged && isRequired === property.required && share === (property.share ?? false);
    const submitted = {
        id: property?.id,
        key: property?.key ?? newKey,
        label: label.trim(),
        slug: slugText,
        kind,
        required: isRequired,
        rules: rulesOf(kind, rules),
        filterable: filterable && canBeFilterable(kind),
        default_filter,
        sortable: canSort && sortable,
        ...linkFields,
        ...(sharedId ? { shared_property_id: sharedId } : {}),
        ...(share ? { share } : {}),
    };
    const losingDisplay = sharedId
        ? typesLosingDisplay(
              sharing?.itemTypes ?? [],
              sharedId,
              sharedPartOf(submitted),
              fieldChoices(links?.entityTypes),
          )
        : [];

    const losingRules = sharedId ? typesLosingRules(sharing?.itemTypes ?? [], sharedId, sharedPartOf(submitted)) : [];

    const saveShared = (accepted = 0) => {
        const path = '/item-types/shared-properties';
        router.visit(sharedId ? `${path}/${sharedId}` : path, {
            method: sharedId ? 'put' : 'post',
            data: { property: sharedPartOf(submitted), ...(accepted > 0 ? { delete_values: accepted } : {}) },
            preserveScroll: true,
            preserveState: true,
            onStart: () => setSaving(true),
            onFinish: () => setSaving(false),
            onSuccess: () => onSubmit(submitted),
            onError: (received) => {
                const { fields, refusal: refused, losingValues } = sharedErrors(received);
                setErrors(fields);
                if (losingValues) {
                    setLosing(losingValues);
                } else if (refused) {
                    setRefusal({
                        title: isPrecisionField(refused.field)
                            ? precisionTitle(submitted, t)
                            : t(refusalTitles[refused.field], { name: submitted.label }),
                        description: t.message(refused.message) ?? '',
                    });
                } else {
                    shake();
                }
            },
        });
    };

    const submit = (event: FormEvent<HTMLFormElement>) => {
        event.preventDefault();
        // The dialog sits inside the type's form in the React tree, where the submit event would bubble up to.
        event.stopPropagation();

        const found: Errors = {};
        if (!label.trim()) found.label = 'errors.required';
        if (!slugText) found.slug = 'errors.required';
        else if (!isSlug(slugText)) found.slug = 'errors.slug_format';
        else if (takenSlugs.includes(slugText)) {
            // A shared property can meet others in several types: the server's message names them the same way.
            found.slug =
                typeName && (isShared || share)
                    ? `errors.slug_taken_in?${new URLSearchParams({ names: typeName })}`
                    : 'errors.slug_taken';
        }

        if (isEntity && !entityType) found.entity_type_id = 'errors.required';
        if (isItem && itemTypes.length === 0) found.linked_item_types = 'errors.required';
        if (linkFields.other_label === label.trim()) found.other_label = 'errors.other_label_same';
        const associated = linkFields.link_value;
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

        setErrors(found);
        if (Object.keys(found).length > 0) {
            shake();
            return;
        }

        if (isShared && !commonUnchanged) {
            // The refusal of the server only names the types.
            const refused = precisionRefusal(
                submitted,
                propertiesUsing(sharing?.itemTypes ?? [], sharedId).flatMap(({ id }) => links?.dateUses[id] ?? []),
                { one: t('shared_properties.item'), other: t('shared_properties.items') },
                t,
            );
            if (refused) setRefusal(refused);
            else saveShared();
            return;
        }

        const refused = refuse?.(submitted);
        if (refused) {
            setRefusal(refused);
            return;
        }

        onSubmit(submitted);
    };

    const twoWayFields = (
        <TwoWayFields
            checked={twoWay}
            onCheckedChange={setTwoWay}
            otherLabel={otherLabel}
            onOtherLabelChange={setOtherLabel}
            error={errors.other_label}
        />
    );

    return (
        <>
            <form onSubmit={submit} noValidate className="flex min-h-0 flex-1 flex-col">
                <FormDialogBody>
                    <FieldGroup>
                        <Field data-invalid={!!errors.label}>
                            <FieldLabel htmlFor="property-label" required>
                                {t('properties.label')}
                            </FieldLabel>
                            <Input
                                id="property-label"
                                value={label}
                                onChange={(event) => {
                                    setLabel(event.target.value);
                                    if (!slugEdited) setSlugText(slug(event.target.value));
                                }}
                                autoComplete="off"
                                autoFocus
                                aria-required
                                aria-invalid={!!errors.label}
                            />
                            <FieldError>{t.message(errors.label)}</FieldError>
                        </Field>
                        <Field data-invalid={!!errors.slug}>
                            <div className="flex items-center gap-1.5">
                                <FieldLabel htmlFor="property-slug" required>
                                    {t('types.slug')}
                                </FieldLabel>
                                <FieldHelp label={t('common.help')}>
                                    {t(isShared ? 'shared_properties.slug_description' : 'properties.slug_description')}
                                </FieldHelp>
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
                                aria-required
                                aria-invalid={!!errors.slug}
                            />
                            <FieldError>{t.message(errors.slug)}</FieldError>
                        </Field>
                        <KindField
                            id="property-kind"
                            label={t('properties.kind')}
                            kinds={propertyKinds.filter((option) => option.kind !== 'item' || sharing)}
                            value={kind}
                            onChange={(chosen) => {
                                setKind(chosen);
                                if (!filterableEdited) setFilterable(filterableByDefault(chosen));
                            }}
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
                        {isItem && (
                            <ItemTypesField
                                id="property-item-types"
                                value={itemTypes}
                                onChange={setItemTypes}
                                error={errors.linked_item_types}
                            />
                        )}
                        {isItem && !isTwoWay && (
                            <Field orientation="horizontal">
                                <Checkbox
                                    id="property-multiple"
                                    checked={multiple}
                                    onCheckedChange={(checked) => setMultiple(checked === true)}
                                />
                                <FieldLabel htmlFor="property-multiple">{t('properties.multiple')}</FieldLabel>
                            </Field>
                        )}
                        {canBeFilterable(kind) && (
                            <Field orientation="horizontal">
                                <Checkbox
                                    id="property-filterable"
                                    checked={filterable}
                                    onCheckedChange={(checked) => {
                                        setFilterable(checked === true);
                                        setFilterableEdited(true);
                                    }}
                                />
                                <FieldLabel htmlFor="property-filterable">{t('properties.filterable')}</FieldLabel>
                                <FieldHelp label={t('common.help')}>{t('properties.filterable_description')}</FieldHelp>
                            </Field>
                        )}
                        {hasRange(kind) && filterable && (
                            <DefaultFilterField value={defaultFilter} onChange={setDefaultFilter} />
                        )}
                        {canSort && (
                            <Field orientation="horizontal">
                                <Checkbox
                                    id="property-sortable"
                                    checked={sortable}
                                    onCheckedChange={(checked) => setSortable(checked === true)}
                                />
                                <FieldLabel htmlFor="property-sortable">{t('properties.sortable')}</FieldLabel>
                                <FieldHelp label={t('common.help')}>{t('properties.sortable_description')}</FieldHelp>
                            </Field>
                        )}
                        {typeName !== undefined && !isTwoWay && (
                            <Field orientation="horizontal">
                                <Checkbox
                                    id="property-required"
                                    checked={required}
                                    onCheckedChange={(checked) => setRequired(checked === true)}
                                />
                                <FieldLabel htmlFor="property-required">{t('properties.required')}</FieldLabel>
                            </Field>
                        )}
                        {sharing && !isShared && (
                            <Field orientation="horizontal">
                                <Checkbox
                                    id="property-share"
                                    checked={share}
                                    onCheckedChange={(checked) => setShare(checked === true)}
                                />
                                <FieldLabel htmlFor="property-share">{t('shared_properties.share')}</FieldLabel>
                                <FieldHelp label={t('common.help')}>
                                    {t('shared_properties.share_description')}
                                </FieldHelp>
                            </Field>
                        )}
                        {isItem && !isShared && share && (
                            <div className="ml-2 flex flex-col gap-4 border-l pl-4">{twoWayFields}</div>
                        )}
                        {isItem && isShared && twoWayFields}
                        {property && sharedId && (
                            <SharedPropertyNote
                                property={{ id: sharedId, label: property.label }}
                                typeName={typeName}
                                isNew={typeName !== undefined && !property.id}
                                disabled={saving}
                                onStopped={() => onSubmit({ ...property, shared_property_id: null })}
                            />
                        )}
                        {(losingDisplay.length > 0 || losingRules.length > 0) && (
                            <Alert>
                                <InfoIcon />
                                <AlertDescription>
                                    {losingDisplay.length > 0 && (
                                        <p>
                                            {t('shared_properties.display_notice', {
                                                names: t.list(losingDisplay.map(({ plural }) => plural)),
                                            })}
                                        </p>
                                    )}
                                    {losingRules.length > 0 && (
                                        <p>
                                            {t('shared_properties.rules_notice', {
                                                names: t.list(losingRules.map(({ plural }) => plural)),
                                            })}
                                        </p>
                                    )}
                                </AlertDescription>
                            </Alert>
                        )}
                    </FieldGroup>
                </FormDialogBody>
                <FormDialogFooter>
                    <Button
                        type="submit"
                        disabled={unchanged || saving}
                        className={shaking.className}
                        onAnimationEnd={shaking.onAnimationEnd}
                    >
                        {property ? t('common.save') : t('common.add')}
                    </Button>
                    <DialogClose render={<Button type="button" variant="outline" />}>{t('common.cancel')}</DialogClose>
                </FormDialogFooter>
            </form>
            <RefusalDialog refusal={refusal} onClose={() => setRefusal(null)} />
            {property && savedLinkValue && (
                <DeleteLinkValuesDialog
                    lost={
                        losing === null
                            ? null
                            : [
                                  {
                                      property: { ...property, id: property.key, link_value: savedLinkValue },
                                      count: losing,
                                  },
                              ]
                    }
                    type={{ singular: t('shared_properties.item'), plural: t('shared_properties.items') }}
                    onClose={() => setLosing(null)}
                    onConfirm={() => saveShared(losing ?? 0)}
                />
            )}
        </>
    );
}

function sameItemTypes(a: LinkedItemTypes | null | undefined, b: LinkedItemTypes | null | undefined): boolean {
    if (!Array.isArray(a) || !Array.isArray(b)) return (a ?? null) === (b ?? null);

    return a.length === b.length && a.every((type) => b.includes(type));
}

/** Whether the links of a shared property show on both items, and what the other one says. */
function TwoWayFields({
    checked,
    onCheckedChange,
    otherLabel,
    onOtherLabelChange,
    error,
}: {
    checked: boolean;
    onCheckedChange: (checked: boolean) => void;
    otherLabel: string;
    onOtherLabelChange: (label: string) => void;
    error: string | undefined;
}) {
    const t = useTranslation();

    return (
        <>
            <Field orientation="horizontal">
                <Checkbox
                    id="property-two-way"
                    checked={checked}
                    onCheckedChange={(checked) => onCheckedChange(checked === true)}
                />
                <FieldLabel htmlFor="property-two-way">{t('properties.two_way')}</FieldLabel>
                <FieldHelp label={t('common.help')}>{t('properties.two_way_description')}</FieldHelp>
            </Field>
            {checked && (
                <Field data-invalid={!!error}>
                    <div className="flex items-center gap-1.5">
                        <FieldLabel htmlFor="property-other-label">{t('properties.other_label')}</FieldLabel>
                        <FieldHelp label={t('common.help')}>{t('properties.other_label_description')}</FieldHelp>
                    </div>
                    <Input
                        id="property-other-label"
                        value={otherLabel}
                        onChange={(event) => onOtherLabelChange(event.target.value)}
                        autoComplete="off"
                        aria-invalid={!!error}
                    />
                    <FieldError>{t.message(error)}</FieldError>
                </Field>
            )}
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
                            <FieldLabel htmlFor="property-link-value-label" required>
                                {t('properties.link_value_label')}
                            </FieldLabel>
                            <Input
                                id="property-link-value-label"
                                value={value.label}
                                onChange={(event) => onChange({ ...value, label: event.target.value })}
                                autoComplete="off"
                                aria-required
                                aria-invalid={!!labelError}
                            />
                            <FieldError>{t.message(labelError)}</FieldError>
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

/** How the filter of a number or a date starts, in the lists. */
function DefaultFilterField({ value, onChange }: { value: NumberFilter; onChange: (value: NumberFilter) => void }) {
    const t = useTranslation();
    const id = 'property-default-filter';

    return (
        <Field>
            <div className="flex items-center gap-1.5">
                <FieldLabel id={id}>{t('properties.default_filter')}</FieldLabel>
                <FieldHelp label={t('common.help')}>{t('properties.default_filter_description')}</FieldHelp>
            </div>
            <Select<NumberFilter>
                value={value}
                onValueChange={(chosen) => chosen && onChange(chosen)}
                items={numberFilters.map(({ mode }) => ({ value: mode, label: t(modeLabels[mode]) }))}
            >
                <SelectTrigger aria-labelledby={id} className="w-full">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>
                    {numberFilters.map(({ mode, hint }) => (
                        <SelectItem key={mode} value={mode}>
                            <span>{t(modeLabels[mode])}</span>
                            <span className="text-muted-foreground text-xs">{t(hint)}</span>
                        </SelectItem>
                    ))}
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
    error: string | undefined;
}) {
    const t = useTranslation();
    const { links } = useTypeFamily();
    const entityTypes = links?.entityTypes ?? [];

    return (
        <Field data-invalid={!!error}>
            <FieldLabel id={id} required>
                {t('properties.entity_type')}
            </FieldLabel>
            <Select<string>
                value={value}
                onValueChange={onChange}
                items={entityTypes.map((type) => ({ value: type.id, label: type.plural }))}
            >
                <SelectTrigger aria-labelledby={id} aria-required aria-invalid={!!error} className="w-full">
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
            <FieldError>{t.message(error)}</FieldError>
        </Field>
    );
}
