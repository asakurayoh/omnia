import type { Page } from '@inertiajs/core';
import { toast } from '@ui-sdk/react/toast';
import { type ComponentProps, createContext, type FormEvent, useContext, useEffect, useRef, useState } from 'react';

import { DuplicateDialog } from '@/components/entities/duplicate-dialog';
import { FormDialogBody, FormDialogContent, FormDialogFooter } from '@/components/form-dialog';
import { ImageField } from '@/components/image-field';
import { type AddingNext, AddButton } from '@/components/items/add-button';
import { itemTitle, newItemTitle, toastItem } from '@/components/items/item-title';
import { EditedItemContext } from '@/components/items/item-combobox';
import { RuleErrors } from '@/components/items/rule-errors';
import { useValueFields, ValueField } from '@/components/items/value-field';
import { Button } from '@/components/ui/button';
import { Dialog, DialogClose } from '@/components/ui/dialog';
import { FieldGroup } from '@/components/ui/field';
import { useLinkedEntities } from '@/hooks/use-entity-links';
import { useFirstError } from '@/hooks/use-first-error';
import { useForm, useJsonForm } from '@/hooks/use-form';
import { useRetained } from '@/hooks/use-retained';
import { useShake } from '@/hooks/use-shake';
import { isConnectionLost, toastConnectionLost } from '@/lib/connection';
import { useTranslation } from '@/lib/i18n';
import { savedImage } from '@/lib/images';
import { withSides } from '@/lib/item-links';
import { isUnreadable } from '@/lib/inputs';
import {
    type Accepted,
    acceptedNames,
    acceptedOf,
    type Draft,
    draftErrors,
    draftOf,
    valuesOf,
} from '@/lib/item-values';
import { startsWithVowel } from '@/lib/text';
import { bodyContainer } from '@/lib/utils';
import type { Entity, EntityType, Item, ItemType, ItemValue } from '@/types';

/** The type of the item or the entity to add, or the one to edit with its type. */
export type ValuesDialogTarget = {
    type: ItemType | EntityType;
    record?: Item | Entity;
    /** The one whose values and image the form of a new one starts with. */
    original?: Item | Entity;
    /** What the form of a new one starts with, by property id. */
    startingValues?: Record<string, ItemValue>;
    /** The id of the one just added, when the form opens again right after it: its first field then takes the focus. */
    follows?: string;
};

/** Where a form is sent, and the field that names its type. */
const families = {
    items: { path: '/items', typeField: 'item_type_id' },
    entities: { path: '/entities', typeField: 'entity_type_id' },
} as const;

type Family = keyof typeof families;

export const FormLevelContext = createContext(0);

/** How many forms are open over each other here: 1 in that of the page, 2 in one opened from its fields. */
export const useFormLevel = () => useContext(FormLevelContext);

/** The form of an item or an entity, one field per property of its type: adds one, or edits one. */
export function ValuesDialog({
    family,
    target,
    onOpenChange,
    onSaved,
    onAddNext,
    inPlace,
    finalFocus,
}: {
    family: Family;
    target: ValuesDialogTarget | null;
    onOpenChange: (open: boolean) => void;
    /** With what was added, when it's `inPlace`. */
    onSaved: (added?: Entity) => void;
    /** With what the form opens on again, once it added one. Without it, the form offers no other way to add. */
    onAddNext?: (target: ValuesDialogTarget) => void;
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
    const latestTarget = useRef(target);
    useEffect(() => {
        latestTarget.current = target;
    }, [target]);
    /** A form closed while it was being saved stays closed. */
    const addNext = (next: ValuesDialogTarget) => {
        if (latestTarget.current === target) onAddNext?.(next);
    };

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
    const keyOf = ({ type, record, original, follows }: ValuesDialogTarget) =>
        original ? `copy-${original.id}` : (record?.id ?? follows ?? type.id);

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
                        <Form
                            key={keyOf(shown)}
                            family={family}
                            {...shown}
                            onSaved={onSaved}
                            onAddNext={onAddNext && addNext}
                        />
                    </FormDialogContent>
                </FormLevelContext>
            )}
        </Dialog>
    );
}

type FormData = {
    values: Draft;
    accepted: Accepted;
    /** The file that replaces the image, if any. */
    image: File | null;
    remove_image: boolean;
};

type FormProps = ValuesDialogTarget & {
    family: Family;
    onSaved: (added?: Entity) => void;
    onAddNext?: (target: ValuesDialogTarget) => void;
};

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
    const { family, type, record, onSaved, onAddNext } = props;
    const { path } = families[family];
    const form = useForm(startOf(props));

    const send: Send = (fields, { next, onSuccess, onError }) => {
        form.transform(() => fields as unknown as typeof form.data);
        const options = {
            // A new one can be on another page than this one, shown from its top.
            preserveScroll: record ? true : ('errors' as const),
            onSuccess: ({ flash }: Page) => {
                onSuccess();
                const added = flash.added as Item | Entity | undefined;
                if (next && added) {
                    onAddNext?.({ type, follows: added.id, original: next === 'copy' ? added : undefined });
                } else {
                    onSaved();
                }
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
        }).catch((error) => {
            if (isConnectionLost(error)) toastConnectionLost(t);
            else toast.error(t('errors.unexpected'));
        });
    };

    return <ValuesForm {...props} form={form} send={send} />;
}

type Send = (
    fields: Record<string, unknown>,
    options: {
        /** What the form opens on again once it's sent, instead of closing. */
        next?: AddingNext;
        onSuccess: () => void;
        onError: (errors: Record<string, string>) => void;
    },
) => void;

type ValuesFormHandle = Pick<
    ReturnType<typeof useForm<FormData>>,
    'data' | 'setData' | 'errors' | 'clearErrors' | 'setError' | 'isDirty' | 'processing'
>;

/** Its text is selected, so that typing replaces it. */
function focusFirstField(fields: HTMLElement) {
    // The unchecked choices of a yes/no can't be reached with Tab.
    const first = [...fields.querySelectorAll<HTMLElement>('input, textarea, button, [tabindex]')].find(
        (element) => element.tabIndex >= 0,
    );
    first?.focus();
    if (first instanceof HTMLInputElement || first instanceof HTMLTextAreaElement) first.select();
}

function ValuesForm({
    family,
    type,
    record,
    original,
    follows,
    onAddNext,
    form,
    send,
}: FormProps & { form: ValuesFormHandle; send: Send }) {
    const t = useTranslation();
    const { named } = useLinkedEntities();
    const { shake, ...shaking } = useShake();
    const level = useFormLevel();
    const [isReadingImage, setIsReadingImage] = useState(false);
    /** The galleries, by property, with an image on its way. */
    const [sending, setSending] = useState<string[]>([]);
    const isWaiting = isReadingImage || sending.length > 0;
    const formElement = useRef<HTMLFormElement>(null);
    const fields = useRef<HTMLDivElement>(null);
    /** How it's being saved, which “Add anyway” goes on with. */
    const next = useRef<AddingNext>(undefined);
    const { properties } = type;
    const { path, typeField } = families[family];
    // An item can always have one, an entity only when its type allows it.
    const hasImage = !('allows_image' in type) || type.allows_image;
    /** What the image of the form comes from, until it's replaced or removed. */
    const source = record ?? original;
    const image = source?.image ?? null;

    /** With neither a file nor `remove`, the saved image stays. */
    const setImage = (file: File | null, remove = false) => {
        form.setData((data) => ({ ...data, image: file, remove_image: remove }));
        form.clearErrors('image');
    };
    const gallery = {
        path: source ? `${path}/${source.id}` : '',
        onSending: (property: string, isSending: boolean) =>
            setSending((others) => {
                const rest = others.filter((id) => id !== property);
                if (isSending) return [...rest, property];

                return rest.length === others.length ? others : rest;
            }),
    };
    /** The title of the other entity that has the same one, when the server refused a duplicate. */
    const duplicate = (form.errors as Record<string, string | undefined>).duplicate;
    const valueFields = useValueFields(form, type);
    /** What the ids of its fields start with: two forms over each other can be of the same type. */
    const formId = `value-${level}`;
    const showFirstError = useFirstError(formElement);

    useEffect(() => {
        if (follows) focusFirstField(fields.current!);
    }, [follows]);

    const submit = (event: FormEvent<HTMLFormElement>) => {
        event.preventDefault();
        // In place, the form sits inside the other one in the React tree, where the submit event would bubble up to.
        event.stopPropagation();
        saveIfValid();
    };

    /** Saves what was typed, unless it has an error; `adding` is what the form opens on again, instead of closing. */
    const saveIfValid = (adding?: AddingNext) => {
        if (isWaiting) return;
        next.current = adding;

        const { elements } = formElement.current!;
        const errors = draftErrors(
            properties,
            form.data.values,
            (name) => isUnreadable(elements, name),
            form.data.accepted,
            type.validation,
        );
        if (Object.keys(errors).length > 0) {
            form.clearErrors();
            form.setError(errors);
            shake();
            showFirstError();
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
                ...(original && properties.some(({ kind }) => kind === 'gallery')
                    ? { copy_galleries_from: original.id }
                    : {}),
                ...(original && properties.some(({ kind }) => kind === 'item') ? { copy_links_from: original.id } : {}),
                ...(acceptDuplicate ? { accept_duplicate: true } : {}),
            },
            {
                next: next.current,
                onSuccess: () => toastItem(record ? 'saved' : 'added', type, named(properties, values), t),
                onError: (errors) => {
                    // It opens its own dialog: nothing in the form is wrong.
                    if (errors.duplicate) return;
                    // The type itself has no field: gone since the page loaded, say.
                    if (errors[typeField]) toast.error(t.message(errors[typeField]));
                    shake();
                    showFirstError();
                },
            },
        );
    };

    return (
        <EditedItemContext value={record?.id}>
            <form ref={formElement} onSubmit={submit} noValidate className="flex min-h-0 flex-1 flex-col">
                <FormDialogBody>
                    <RuleErrors form={formId} errors={form.errors} />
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
                        <FieldGroup ref={fields}>
                            {withSides(properties).map((property) => (
                                <ValueField
                                    key={property.id}
                                    property={property}
                                    id={`${formId}-${property.id}`}
                                    form={formId}
                                    fields={valueFields}
                                    beside={!hasImage}
                                    gallery={gallery}
                                />
                            ))}
                        </FieldGroup>
                    </div>
                </FormDialogBody>
                <FormDialogFooter>
                    {onAddNext && !record ? (
                        <AddButton
                            type={type}
                            withImage={hasImage}
                            disabled={form.processing || isWaiting}
                            onAddNext={saveIfValid}
                            {...shaking}
                        />
                    ) : (
                        <Button
                            type="submit"
                            disabled={form.processing || isWaiting || (!!record && !form.isDirty)}
                            {...shaking}
                        >
                            {t(record ? 'common.save' : 'common.add')}
                        </Button>
                    )}
                    <DialogClose render={<Button type="button" variant="outline" />}>{t('common.cancel')}</DialogClose>
                </FormDialogFooter>
                <DuplicateDialog
                    existing={duplicate}
                    type={type}
                    editing={!!record}
                    disabled={isWaiting}
                    onClose={() => form.clearErrors('duplicate' as keyof typeof form.errors)}
                    onAccept={() => save(true)}
                />
            </form>
        </EditedItemContext>
    );
}
