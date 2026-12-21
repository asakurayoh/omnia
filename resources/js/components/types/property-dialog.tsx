import { AlignLeftIcon, HashIcon, LinkIcon, type LucideIcon, ToggleRightIcon, TypeIcon } from 'lucide-react';
import { type FormEvent, useState } from 'react';

import { FormDialogBody, FormDialogContent, FormDialogFooter } from '@/components/form-dialog';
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
import { slug } from '@/lib/slug';
import { bodyContainer } from '@/lib/utils';
import type { PropertyDraft, PropertyKind } from '@/types';

export const propertyKinds: { kind: PropertyKind; icon: LucideIcon; label: TranslationKey; hint: TranslationKey }[] = [
    { kind: 'text', icon: TypeIcon, label: 'properties.kind_text', hint: 'properties.kind_text_hint' },
    {
        kind: 'long_text',
        icon: AlignLeftIcon,
        label: 'properties.kind_long_text',
        hint: 'properties.kind_long_text_hint',
    },
    { kind: 'number', icon: HashIcon, label: 'properties.kind_number', hint: 'properties.kind_number_hint' },
    { kind: 'boolean', icon: ToggleRightIcon, label: 'properties.kind_boolean', hint: 'properties.kind_boolean_hint' },
    { kind: 'entity', icon: LinkIcon, label: 'properties.kind_entity', hint: 'properties.kind_entity_hint' },
];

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

type Errors = Partial<Record<'label' | 'slug' | 'entity_type_id', TranslationKey>>;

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
    const [errors, setErrors] = useState<Errors>({});
    const [refusal, setRefusal] = useState<Refusal | null>(null);
    useClearChangedErrors({ label, slug: slugText, entity_type_id: entityType }, errors, (fields) =>
        setErrors((shown) => Object.fromEntries(Object.entries(shown).filter(([field]) => !fields.includes(field)))),
    );
    const isEntity = kind === 'entity';
    // Only item types have properties that link to entities.
    const kinds = propertyKinds.filter((option) => option.kind !== 'entity' || links);
    const entityTypes = links?.entityTypes ?? [];
    const linkFields = links && {
        entity_type_id: isEntity ? entityType : null,
        multiple: isEntity && multiple,
    };
    const unchanged =
        !!property &&
        label.trim() === property.label &&
        slugText === property.slug &&
        kind === property.kind &&
        required === property.required &&
        (linkFields?.entity_type_id ?? null) === (property.entity_type_id ?? null) &&
        (linkFields?.multiple ?? false) === (property.multiple ?? false);

    const submit = (event: FormEvent) => {
        event.preventDefault();
        // The dialog sits inside the type's form in the React tree, where the submit event would bubble up to.
        event.stopPropagation();

        const found: Errors = {};
        if (!label.trim()) found.label = 'errors.required';
        if (!slugText) found.slug = 'errors.required';
        else if (!isSlug(slugText)) found.slug = 'errors.slug_format';
        else if (takenSlugs.includes(slugText)) found.slug = 'errors.slug_taken';

        if (isEntity && !entityType) found.entity_type_id = 'errors.required';

        const submitted = {
            id: property?.id,
            key: property?.key ?? crypto.randomUUID(),
            label: label.trim(),
            slug: slugText,
            kind,
            required,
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
            <form onSubmit={submit} className="flex min-h-0 flex-1 flex-col">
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
                        <Field>
                            <FieldLabel id="property-kind">{t('properties.kind')}</FieldLabel>
                            <Select<PropertyKind>
                                value={kind}
                                onValueChange={(value) => {
                                    if (value) setKind(value);
                                }}
                                items={kinds.map(({ kind: value, label }) => ({ value, label: t(label) }))}
                            >
                                <SelectTrigger aria-labelledby="property-kind" className="w-full">
                                    <SelectValue />
                                </SelectTrigger>
                                <SelectContent>
                                    {kinds.map(({ kind: value, icon: Icon, label: kindLabel, hint }) => {
                                        const impossible = value === 'entity' && entityTypes.length === 0;

                                        return (
                                            <SelectItem key={value} value={value} disabled={impossible}>
                                                <Icon />
                                                <span>{t(kindLabel)}</span>
                                                <span className="text-muted-foreground text-xs">
                                                    {t(impossible ? 'properties.kind_entity_none_hint' : hint)}
                                                </span>
                                            </SelectItem>
                                        );
                                    })}
                                </SelectContent>
                            </Select>
                        </Field>
                        {isEntity && (
                            <>
                                <Field data-invalid={!!errors.entity_type_id}>
                                    <FieldLabel id="property-entity-type">{t('properties.entity_type')}</FieldLabel>
                                    <Select<string>
                                        value={entityType}
                                        onValueChange={setEntityType}
                                        items={entityTypes.map(({ id, plural }) => ({ value: id, label: plural }))}
                                    >
                                        <SelectTrigger
                                            aria-labelledby="property-entity-type"
                                            aria-invalid={!!errors.entity_type_id}
                                            className="w-full"
                                        >
                                            <SelectValue placeholder={t('properties.entity_type_placeholder')} />
                                        </SelectTrigger>
                                        <SelectContent>
                                            {entityTypes.map(({ id, plural }) => (
                                                <SelectItem key={id} value={id}>
                                                    {plural}
                                                </SelectItem>
                                            ))}
                                        </SelectContent>
                                    </Select>
                                    <FieldError>{errors.entity_type_id && t(errors.entity_type_id)}</FieldError>
                                </Field>
                                <Field orientation="horizontal">
                                    <Checkbox
                                        id="property-multiple"
                                        checked={multiple}
                                        onCheckedChange={(checked) => setMultiple(checked === true)}
                                    />
                                    <FieldLabel htmlFor="property-multiple">{t('properties.multiple')}</FieldLabel>
                                </Field>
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
