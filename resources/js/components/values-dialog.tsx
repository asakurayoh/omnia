import { toast } from '@ui-sdk/react/toast';
import type { FormEvent } from 'react';

import { DuplicateDialog } from '@/components/entities/duplicate-dialog';
import { FormDialogBody, FormDialogContent, FormDialogFooter } from '@/components/form-dialog';
import { ImageField } from '@/components/image-field';
import { EntityField } from '@/components/items/entity-field';
import { itemTitle, newItemTitle, toastItem } from '@/components/items/item-title';
import { Button } from '@/components/ui/button';
import { Dialog, DialogClose } from '@/components/ui/dialog';
import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { SegmentedControl, SegmentedControlItem } from '@/components/ui/segmented-control';
import { Textarea } from '@/components/ui/textarea';
import { useLinkedEntities } from '@/hooks/use-entity-links';
import { useForm, useJsonForm } from '@/hooks/use-form';
import { useRetained } from '@/hooks/use-retained';
import { useShake } from '@/hooks/use-shake';
import { useTranslation } from '@/lib/i18n';
import { savedImage } from '@/lib/images';
import { type Draft, draftErrors, draftOf, type DraftValue, valuesOf } from '@/lib/item-values';
import { bodyContainer, cn } from '@/lib/utils';
import type { Entity, EntityType, Item, ItemType, ItemValue, Property } from '@/types';

/** The type of the item or the entity to add, or the one to edit with its type. */
export type ValuesDialogTarget = {
    type: ItemType | EntityType;
    record?: Item | Entity;
    /** What the form of a new one starts with, by property id. */
    startingValues?: Record<string, ItemValue>;
};

/** Where a form is sent, and the field that names its type. */
const families = {
    items: { path: '/items', typeField: 'item_type_id' },
    entities: { path: '/entities', typeField: 'entity_type_id' },
} as const;

type Family = keyof typeof families;

type Choice = 'unset' | 'yes' | 'no';

/** The form of an item or an entity, one field per property of its type: adds one, or edits one. */
export function ValuesDialog({
    family,
    target,
    onOpenChange,
    onSaved,
    inPlace,
}: {
    family: Family;
    target: ValuesDialogTarget | null;
    onOpenChange: (open: boolean) => void;
    /** With what was added, when it's `inPlace`. */
    onSaved: (added?: Entity) => void;
    /** Adds an entity over the form of an item, which keeps everything typed in it: the page isn't reloaded. */
    inPlace?: boolean;
}) {
    const t = useTranslation();
    const { named } = useLinkedEntities();
    const shown = useRetained(target);
    const Form = inPlace ? InPlaceForm : VisitForm;

    const title = ({ type, record }: ValuesDialogTarget) =>
        record
            ? t('items.edit_title', { name: itemTitle(type, named(type.properties, record.values), t) })
            : newItemTitle(type, t);

    return (
        // In place, rendered at the end of the body, so its form isn't nested in the item's.
        <Dialog open={!!target} onOpenChange={onOpenChange} container={inPlace ? bodyContainer() : undefined}>
            {shown && (
                <FormDialogContent wide title={title(shown)}>
                    <Form key={shown.record?.id ?? shown.type.id} family={family} {...shown} onSaved={onSaved} />
                </FormDialogContent>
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
    /** The file that replaces the image, if any. */
    image: File | null;
    remove_image: boolean;
};

type FormProps = ValuesDialogTarget & { family: Family; onSaved: (added?: Entity) => void };

const startOf = ({ type, record, startingValues }: ValuesDialogTarget): FormData => ({
    values: draftOf(type.properties, record?.values ?? startingValues ?? {}),
    image: null,
    remove_image: false,
});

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

function ValuesForm({ family, type, record, form, send }: FormProps & { form: ValuesFormHandle; send: Send }) {
    const t = useTranslation();
    const { named } = useLinkedEntities();
    const { shake, ...shaking } = useShake();
    const { properties } = type;
    const { path, typeField } = families[family];
    // An item can always have one, an entity only when its type allows it.
    const hasImage = !('allows_image' in type) || type.allows_image;
    const image = record?.image ?? null;

    // Given a function, Inertia keeps the chosen file itself rather than a copy.
    const setValue = (id: string, value: DraftValue) =>
        form.setData((data) => ({ ...data, values: { ...data.values, [id]: value } }));
    /** With neither a file nor `remove`, the saved image stays. */
    const setImage = (file: File | null, remove = false) => {
        form.setData((data) => ({ ...data, image: file, remove_image: remove }));
        form.clearErrors('image');
    };
    /** The title of the other entity that has the same one, when the server refused a duplicate. */
    const duplicate = (form.errors as Record<string, string | undefined>).duplicate;
    const errorOf = (id: string) => t.message(form.errors[`values.${id}`]);

    const submit = (event: FormEvent<HTMLFormElement>) => {
        event.preventDefault();
        // In place, the form sits inside the item's in the React tree, where the submit event would bubble up to.
        event.stopPropagation();

        // A number input reports text it can't read as empty, with `badInput`.
        const fields = event.currentTarget.elements;
        const errors = draftErrors(properties, form.data.values, (id) => {
            const input = fields.namedItem(id);

            return input instanceof HTMLInputElement && input.validity.badInput;
        });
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
        send(
            {
                ...(record ? {} : { [typeField]: type.id }),
                // A form with a file turns every field into text: as JSON, numbers and yes/no stay what they are.
                values: form.data.image ? JSON.stringify(values) : values,
                ...(form.data.image ? { image: form.data.image } : {}),
                ...(form.data.remove_image ? { remove_image: true } : {}),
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
                                    record && image && !form.data.remove_image
                                        ? savedImage(`${path}/${record.id}`, image)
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
                                error={t.message(form.errors.image)}
                            />
                        </div>
                    )}
                    <FieldGroup>
                        {properties.map((property) => {
                            const error = errorOf(property.id);
                            const fieldId = `value-${property.id}`;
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
                                    data-invalid={!!error}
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
                                            htmlFor={fieldId}
                                            className={cn(!hasImage && '@md/field-group:pt-2')}
                                        >
                                            {label}
                                        </FieldLabel>
                                    )}
                                    <PropertyControl
                                        property={property}
                                        id={fieldId}
                                        value={form.data.values[property.id] ?? null}
                                        onChange={(value) => setValue(property.id, value)}
                                        onEdit={() => error && form.clearErrors(`values.${property.id}`)}
                                        invalid={!!error}
                                    />
                                    <FieldError className={cn(!hasImage && '@md/field-group:col-start-2')}>
                                        {error}
                                    </FieldError>
                                </Field>
                            );
                        })}
                    </FieldGroup>
                </div>
            </FormDialogBody>
            <FormDialogFooter>
                <Button
                    type="submit"
                    disabled={form.processing || (!!record && !form.isDirty)}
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
                onClose={() => form.clearErrors('duplicate' as keyof typeof form.errors)}
                onAccept={() => save(true)}
            />
        </form>
    );
}

/** The field of a property, by its kind. */
function PropertyControl({
    property,
    id,
    value,
    onChange,
    onEdit,
    invalid,
}: {
    property: Property;
    id: string;
    value: DraftValue;
    onChange: (value: DraftValue) => void;
    /** Called on every edit, even one that leaves the value as it was. */
    onEdit: () => void;
    invalid: boolean;
}) {
    const t = useTranslation();

    if (property.kind === 'entity') {
        return (
            <EntityField
                property={property}
                id={id}
                value={Array.isArray(value) ? value : []}
                onChange={onChange}
                invalid={invalid}
            />
        );
    }

    const text = Array.isArray(value) ? '' : (value ?? '');

    switch (property.kind) {
        case 'long_text':
            return (
                <Textarea
                    id={id}
                    value={text}
                    onChange={(event) => onChange(event.target.value)}
                    aria-invalid={invalid}
                    className="min-h-24"
                />
            );
        case 'number':
            return (
                <Input
                    id={id}
                    name={property.id}
                    type="number"
                    step="1"
                    value={text}
                    onChange={(event) => onChange(event.target.value)}
                    // Text a number input can't read stays empty as it grows, so editing it changes no value.
                    onInput={onEdit}
                    aria-invalid={invalid}
                />
            );
        case 'boolean': {
            // A required yes/no has no “Not set” and starts with nothing chosen.
            const choices: { choice: Choice; label: string }[] = [
                ...(property.required ? [] : [{ choice: 'unset' as const, label: t('items.not_set') }]),
                { choice: 'yes', label: t('common.yes') },
                { choice: 'no', label: t('common.no') },
            ];

            return (
                <div>
                    <SegmentedControl<Choice>
                        value={(value as Choice | null) ?? (property.required ? null : 'unset')}
                        onValueChange={(choice) => choice && onChange(choice === 'unset' ? null : choice)}
                        aria-labelledby={`${id}-label`}
                        aria-invalid={invalid}
                    >
                        {choices.map(({ choice, label }) => (
                            <SegmentedControlItem key={choice} value={choice}>
                                {label}
                            </SegmentedControlItem>
                        ))}
                    </SegmentedControl>
                </div>
            );
        }
        case 'text':
            return (
                <Input
                    id={id}
                    value={text}
                    onChange={(event) => onChange(event.target.value)}
                    autoComplete="off"
                    aria-invalid={invalid}
                />
            );
        default: {
            // A new property kind states its field here.
            const unknown: never = property.kind;
            throw new Error(`No field for the property kind ${String(unknown)}`);
        }
    }
}
