import { toast } from '@ui-sdk/react/toast';
import { type ComponentProps, createContext, type FormEvent, useContext, useState } from 'react';

import { DuplicateDialog } from '@/components/entities/duplicate-dialog';
import { FormDialogBody, FormDialogContent, FormDialogFooter } from '@/components/form-dialog';
import { ImageField } from '@/components/image-field';
import { AddressField } from '@/components/items/address-field';
import { EntityRows } from '@/components/items/entity-rows';
import { itemTitle, newItemTitle, toastItem } from '@/components/items/item-title';
import { PropertyControl } from '@/components/items/property-control';
import { isRefused, ValueError, type ValueProblem } from '@/components/items/value-error';
import { Button } from '@/components/ui/button';
import { Dialog, DialogClose } from '@/components/ui/dialog';
import { Field, FieldGroup, FieldLabel } from '@/components/ui/field';
import { useLinkedEntities } from '@/hooks/use-entity-links';
import { useForm, useJsonForm } from '@/hooks/use-form';
import { useRetained } from '@/hooks/use-retained';
import { useShake } from '@/hooks/use-shake';
import { useTranslation } from '@/lib/i18n';
import { savedImage } from '@/lib/images';
import { isUnreadable } from '@/lib/inputs';
import {
    type Accepted,
    acceptedNames,
    acceptedOf,
    type Draft,
    draftErrors,
    draftOf,
    type DraftValue,
    linkInputName,
    rowAcceptance,
    stillAccepted,
    valuesOf,
} from '@/lib/item-values';
import { formatError, isFormatError } from '@/lib/property-rules';
import { startsWithVowel } from '@/lib/text';
import { bodyContainer, cn } from '@/lib/utils';
import { isWebAddress } from '@/lib/web-address';
import type { Entity, EntityType, Item, ItemType, ItemValue, PropertyRules } from '@/types';

/** The type of the item or the entity to add, or the one to edit with its type. */
export type ValuesDialogTarget = {
    type: ItemType | EntityType;
    record?: Item | Entity;
    /** The one whose values and image the form of a new one starts with. */
    original?: Item | Entity;
    /** What the form of a new one starts with, by property id. */
    startingValues?: Record<string, ItemValue>;
};

/** Where a form is sent, and the field that names its type. */
const families = {
    items: { path: '/items', typeField: 'item_type_id' },
    entities: { path: '/entities', typeField: 'entity_type_id' },
} as const;

type Family = keyof typeof families;

const FormLevelContext = createContext(0);

/** How many forms are open over each other here: 1 in that of the page, 2 in one opened from its fields. */
export const useFormLevel = () => useContext(FormLevelContext);

/** The form of an item or an entity, one field per property of its type: adds one, or edits one. */
export function ValuesDialog({
    family,
    target,
    onOpenChange,
    onSaved,
    inPlace,
    finalFocus,
}: {
    family: Family;
    target: ValuesDialogTarget | null;
    onOpenChange: (open: boolean) => void;
    /** With what was added, when it's `inPlace`. */
    onSaved: (added?: Entity) => void;
    /** Adds an entity over another form, which keeps everything typed in it: the page isn't reloaded. */
    inPlace?: boolean;
    /** Where the focus goes once it closes, when it isn't what opened it. */
    finalFocus?: ComponentProps<typeof FormDialogContent>['finalFocus'];
}) {
    const t = useTranslation();
    const { named } = useLinkedEntities();
    const shown = useRetained(target);
    const Form = inPlace ? InPlaceForm : VisitForm;
    const level = useFormLevel() + 1;

    const title = ({ type, record }: ValuesDialogTarget) =>
        record
            ? t('items.edit_title', { name: itemTitle(type, named(type.properties, record.values), t) })
            : newItemTitle(type, t);

    const description = ({ type, original }: ValuesDialogTarget) => {
        if (!original) return undefined;
        const name = itemTitle(type, named(type.properties, original.values), t);

        return t(startsWithVowel(name, t.locale) ? 'items.copied_from_vowel' : 'items.copied_from', { name });
    };

    /** Another one starts another form, even while the one before is still closing. */
    const keyOf = ({ type, record, original }: ValuesDialogTarget) =>
        original ? `copy-${original.id}` : (record?.id ?? type.id);

    return (
        // In place, rendered at the end of the body, so its form isn't nested in the other one.
        <Dialog open={!!target} onOpenChange={onOpenChange} container={inPlace ? bodyContainer() : undefined}>
            {shown && (
                <FormLevelContext value={level}>
                    <FormDialogContent
                        wide
                        title={title(shown)}
                        description={description(shown)}
                        finalFocus={finalFocus}
                    >
                        <Form key={keyOf(shown)} family={family} {...shown} onSaved={onSaved} />
                    </FormDialogContent>
                </FormLevelContext>
            )}
        </Dialog>
    );
}

/**
 * In a form without an image, from the container width of a field group up, a label sits at the left of its field, its
 * error under the field.
 */
const besideField =
    '@md/field-group:grid @md/field-group:grid-cols-[10rem_minmax(0,1fr)] @md/field-group:gap-x-4 @md/field-group:gap-y-2';

type FormData = {
    values: Draft;
    accepted: Accepted;
    /** The file that replaces the image, if any. */
    image: File | null;
    remove_image: boolean;
};

type FormProps = ValuesDialogTarget & { family: Family; onSaved: (added?: Entity) => void };

const startOf = ({ type, record, original, startingValues }: ValuesDialogTarget): FormData => {
    const values = draftOf(type.properties, (record ?? original)?.values ?? startingValues ?? {});

    return {
        values,
        accepted: record ? acceptedOf(type.properties, values) : [],
        image: null,
        remove_image: false,
    };
};

/** Sends the form as a visit: the page comes back with what was saved. */
function VisitForm(props: FormProps) {
    const { family, record, onSaved } = props;
    const { path } = families[family];
    const form = useForm(startOf(props));

    const send: Send = (fields, { onSuccess, onError }) => {
        form.transform(() => fields as unknown as typeof form.data);
        const options = {
            // A new one can be on another page than this one, shown from its top.
            preserveScroll: record ? true : ('errors' as const),
            onSuccess: () => {
                onSuccess();
                onSaved();
            },
            onError,
        };

        if (record) form.put(`${path}/${record.id}`, options);
        else form.post(path, options);
    };

    return <ValuesForm {...props} form={form} send={send} />;
}

/** Adds an entity without a visit, and hands it over. */
function InPlaceForm(props: FormProps) {
    const t = useTranslation();
    const form = useJsonForm<FormData, Entity>(startOf(props));

    const send: Send = (fields, { onSuccess, onError }) => {
        form.transform(() => fields as unknown as typeof form.data);
        form.post(families[props.family].path, {
            onSuccess: (added) => {
                onSuccess();
                props.onSaved(added);
            },
            onError: (errors) => onError(errors as Record<string, string>),
        }).catch(() => toast.error(t('errors.unexpected')));
    };

    return <ValuesForm {...props} form={form} send={send} />;
}

type Send = (
    fields: Record<string, unknown>,
    options: { onSuccess: () => void; onError: (errors: Record<string, string>) => void },
) => void;

type ValuesFormHandle = Pick<
    ReturnType<typeof useForm<FormData>>,
    'data' | 'setData' | 'errors' | 'clearErrors' | 'setError' | 'isDirty' | 'processing'
>;

function ValuesForm({
    family,
    type,
    record,
    original,
    form,
    send,
}: FormProps & { form: ValuesFormHandle; send: Send }) {
    const t = useTranslation();
    const { named } = useLinkedEntities();
    const { shake, ...shaking } = useShake();
    const level = useFormLevel();
    const [isReadingImage, setIsReadingImage] = useState(false);
    const { properties } = type;
    const { path, typeField } = families[family];
    // An item can always have one, an entity only when its type allows it.
    const hasImage = !('allows_image' in type) || type.allows_image;
    /** What the image of the form comes from, until it's replaced or removed. */
    const source = record ?? original;
    const image = source?.image ?? null;

    // Given a function, Inertia keeps the chosen file itself rather than a copy.
    const setValue = (id: string, value: DraftValue) =>
        form.setData((data) => ({
            ...data,
            values: { ...data.values, [id]: value },
            accepted: stillAccepted(data.accepted, id, data.values[id], value),
        }));
    /** With neither a file nor `remove`, the saved image stays. */
    const setImage = (file: File | null, remove = false) => {
        form.setData((data) => ({ ...data, image: file, remove_image: remove }));
        form.clearErrors('image');
    };
    /** The title of the other entity that has the same one, when the server refused a duplicate. */
    const duplicate = (form.errors as Record<string, string | undefined>).duplicate;
    /** By the id of a property, followed by the position of the row for a value associated with an entity. */
    const errorOf = (field: string) => form.errors[`values.${field}`];
    const clearError = (field: string) => errorOf(field) && form.clearErrors(`values.${field}`);
    /**
     * What is wrong with a value: the error of its `field`, or the format it was accepted without, whose `acceptance` is
     * its name in `Accepted`.
     */
    const problemOf = (
        field: string,
        acceptance: string,
        rules: PropertyRules | null | undefined,
        value: DraftValue,
    ): ValueProblem | undefined => {
        const accepted = form.data.accepted.includes(acceptance);
        const error = errorOf(field) ?? (accepted ? formatError(rules, value) : undefined);
        const message = t.message(error);
        if (!message) return undefined;
        if (!isFormatError(error)) return { message };

        return {
            message,
            acceptance: {
                accepted,
                onChange: (accept) => {
                    form.setData((data) => ({
                        ...data,
                        accepted: accept
                            ? [...data.accepted, acceptance]
                            : data.accepted.filter((name) => name !== acceptance),
                    }));
                    // Without it, the checkbox would go away with the acceptance.
                    if (!accept && error) form.setError(`values.${field}`, error);
                },
            },
        };
    };

    const submit = (event: FormEvent<HTMLFormElement>) => {
        event.preventDefault();
        // In place, the form sits inside the other one in the React tree, where the submit event would bubble up to.
        event.stopPropagation();
        if (isReadingImage) return;

        const fields = event.currentTarget.elements;
        const errors = draftErrors(
            properties,
            form.data.values,
            (name) => isUnreadable(fields, name),
            form.data.accepted,
        );
        if (Object.keys(errors).length > 0) {
            form.clearErrors();
            form.setError(errors);
            shake();
            return;
        }

        save();
    };

    /** `acceptDuplicate` saves an entity whose title another one already has, which the server refuses otherwise. */
    const save = (acceptDuplicate = false) => {
        const values = valuesOf(properties, form.data.values);
        const accepted = acceptedNames(properties, form.data.values, form.data.accepted);
        send(
            {
                ...(record ? {} : { [typeField]: type.id }),
                // A form with a file turns every field into text: as JSON, numbers and yes/no stay what they are.
                values: form.data.image ? JSON.stringify(values) : values,
                ...(accepted.length > 0 ? { accept_format: accepted } : {}),
                ...(form.data.image ? { image: form.data.image } : {}),
                ...(record && form.data.remove_image ? { remove_image: true } : {}),
                ...(original?.image && hasImage && !form.data.image && !form.data.remove_image
                    ? { copy_image_from: original.id }
                    : {}),
                ...(acceptDuplicate ? { accept_duplicate: true } : {}),
            },
            {
                onSuccess: () => toastItem(record ? 'saved' : 'added', type, named(properties, values), t),
                onError: (errors) => {
                    // It opens its own dialog: nothing in the form is wrong.
                    if (errors.duplicate) return;
                    // The type itself has no field: gone since the page loaded, say.
                    if (errors[typeField]) toast.error(t.message(errors[typeField]));
                    shake();
                },
            },
        );
    };

    return (
        <form onSubmit={submit} noValidate className="flex min-h-0 flex-1 flex-col">
            <FormDialogBody>
                <div className="flex flex-col gap-5 sm:flex-row sm:items-start">
                    {hasImage && (
                        <div className="shrink-0 sm:w-32">
                            <ImageField
                                file={form.data.image}
                                saved={
                                    source && image && !form.data.remove_image
                                        ? savedImage(`${path}/${source.id}`, image)
                                        : null
                                }
                                onChange={(file) => setImage(file)}
                                onRemove={() => setImage(null, !!image)}
                                onRestore={
                                    image && (form.data.image || form.data.remove_image)
                                        ? () => setImage(null)
                                        : undefined
                                }
                                onRefuse={(error) => form.setError('image', error)}
                                onReading={setIsReadingImage}
                                error={t.message(form.errors.image)}
                            />
                        </div>
                    )}
                    <FieldGroup>
                        {properties.map((property) => {
                            // Two forms over each other can be of the same type.
                            const fieldId = `value-${level}-${property.id}`;
                            const value = form.data.values[property.id] ?? null;
                            const problem = problemOf(property.id, property.id, property.rules, value);
                            const label = (
                                <span>
                                    {property.label}
                                    {!property.required && (
                                        <>
                                            {' '}
                                            <span className="text-muted-foreground font-normal">
                                                – {t('common.optional')}
                                            </span>
                                        </>
                                    )}
                                </span>
                            );

                            return (
                                <Field
                                    key={property.id}
                                    data-invalid={isRefused(problem)}
                                    className={cn(!hasImage && besideField)}
                                >
                                    {property.kind === 'boolean' ? (
                                        <FieldLabel
                                            id={`${fieldId}-label`}
                                            className={cn(!hasImage && '@md/field-group:pt-2')}
                                        >
                                            {label}
                                        </FieldLabel>
                                    ) : (
                                        <FieldLabel
                                            id={`${fieldId}-label`}
                                            htmlFor={fieldId}
                                            className={cn(!hasImage && '@md/field-group:pt-2')}
                                        >
                                            {label}
                                        </FieldLabel>
                                    )}
                                    {Array.isArray(value) ? (
                                        <EntityRows
                                            property={property}
                                            id={fieldId}
                                            rows={value}
                                            onChange={(rows) => setValue(property.id, rows)}
                                            invalid={isRefused(problem)}
                                            problemOf={(row, position) =>
                                                problemOf(
                                                    linkInputName(property.id, position),
                                                    rowAcceptance(property.id, row.key),
                                                    property.link_value?.rules,
                                                    row.value,
                                                )
                                            }
                                            onEdit={(row) => clearError(`${property.id}.${row}`)}
                                        />
                                    ) : property.kind === 'url' ? (
                                        <AddressField
                                            id={fieldId}
                                            value={isWebAddress(value) ? value : { url: '', text: '' }}
                                            onChange={(changed) => setValue(property.id, changed)}
                                            errors={{
                                                // The server has a single error for both.
                                                url: t.message(errorOf(`${property.id}.url`) ?? errorOf(property.id)),
                                                text: t.message(errorOf(`${property.id}.text`)),
                                            }}
                                        />
                                    ) : (
                                        <PropertyControl
                                            // Restated, so that TypeScript knows it isn't a web address.
                                            property={{ ...property, kind: property.kind }}
                                            id={fieldId}
                                            name={property.id}
                                            value={isWebAddress(value) ? null : value}
                                            onChange={(changed) => setValue(property.id, changed)}
                                            onEdit={() => clearError(property.id)}
                                            invalid={isRefused(problem)}
                                        />
                                    )}
                                    {/* `AddressField` shows its own. */}
                                    {property.kind !== 'url' && (
                                        <ValueError
                                            problem={problem}
                                            id={fieldId}
                                            className={cn(!hasImage && '@md/field-group:col-start-2')}
                                        />
                                    )}
                                </Field>
                            );
                        })}
                    </FieldGroup>
                </div>
            </FormDialogBody>
            <FormDialogFooter>
                <Button
                    type="submit"
                    disabled={form.processing || isReadingImage || (!!record && !form.isDirty)}
                    className={shaking.className}
                    onAnimationEnd={shaking.onAnimationEnd}
                >
                    {t(record ? 'common.save' : 'common.add')}
                </Button>
                <DialogClose render={<Button type="button" variant="outline" />}>{t('common.cancel')}</DialogClose>
            </FormDialogFooter>
            <DuplicateDialog
                existing={duplicate}
                type={type}
                editing={!!record}
                disabled={isReadingImage}
                onClose={() => form.clearErrors('duplicate' as keyof typeof form.errors)}
                onAccept={() => save(true)}
            />
        </form>
    );
}
