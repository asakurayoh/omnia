import { useForm } from '@inertiajs/react';
import { toast } from '@ui-sdk/react/toast';
import type { FormEvent } from 'react';

import { FormDialogBody, FormDialogContent, FormDialogFooter } from '@/components/form-dialog';
import { itemTitle, toastItem } from '@/components/items/item-title';
import { Button } from '@/components/ui/button';
import { Dialog, DialogClose } from '@/components/ui/dialog';
import { Field, FieldError, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { SegmentedControl, SegmentedControlItem } from '@/components/ui/segmented-control';
import { Textarea } from '@/components/ui/textarea';
import { useRetained } from '@/hooks/use-retained';
import { useShake } from '@/hooks/use-shake';
import { useTranslation } from '@/lib/i18n';
import { lowercaseName } from '@/lib/text';
import type { Item, ItemType, ItemValue, Property } from '@/types';

/** The type of the item to add, or the item to edit with its type. */
export type ItemDialogTarget = { itemType: ItemType; item?: Item };

/**
 * The value of each field as the form holds it: the text typed, even for a number, and `yes`, `no` or `null` (not set)
 * for a yes/no.
 */
type Draft = Record<string, string | null>;

type Choice = 'unset' | 'yes' | 'no';

function draftOf(properties: Property[], values: Item['values']): Draft {
    return Object.fromEntries(
        properties.map(({ id, kind }) => {
            const value = values[id];
            if (kind === 'boolean') return [id, value === true ? 'yes' : value === false ? 'no' : null];

            return [id, value === undefined ? '' : String(value)];
        }),
    );
}

/** The values as the server takes them: `null` when empty, numbers as numbers, yes/no as booleans. */
function valuesOf(properties: Property[], draft: Draft): Record<string, ItemValue | null> {
    return Object.fromEntries(
        properties.map(({ id, kind }) => {
            const text = draft[id];
            if (kind === 'boolean') return [id, text === 'yes' ? true : text === 'no' ? false : null];
            if (!text?.trim()) return [id, null];

            return [id, kind === 'number' ? Number(text) : text];
        }),
    );
}

/** The form of an item, one field per property of its type: adds an item, or edits one. */
export function ItemDialog({
    target,
    onOpenChange,
    onSaved,
}: {
    target: ItemDialogTarget | null;
    onOpenChange: (open: boolean) => void;
    onSaved: () => void;
}) {
    const t = useTranslation();
    const shown = useRetained(target);

    const title = ({ itemType, item }: ItemDialogTarget) =>
        item
            ? t('items.edit_title', { name: itemTitle(itemType, item.values, t) })
            : t(`items.new_${itemType.gender}`, { name: lowercaseName(itemType.singular.trim()) });

    return (
        <Dialog open={!!target} onOpenChange={onOpenChange}>
            {shown && (
                <FormDialogContent wide title={title(shown)}>
                    <ItemForm key={shown.item?.id ?? shown.itemType.id} {...shown} onSaved={onSaved} />
                </FormDialogContent>
            )}
        </Dialog>
    );
}

/** From the container width of a field group up, a label sits at the left of its field, its error under the field. */
const besideField =
    '@md/field-group:grid @md/field-group:grid-cols-[10rem_minmax(0,1fr)] @md/field-group:gap-x-4 @md/field-group:gap-y-2';

function ItemForm({ itemType, item, onSaved }: ItemDialogTarget & { onSaved: () => void }) {
    const t = useTranslation();
    const { shake, ...shaking } = useShake();
    const { properties } = itemType;
    const form = useForm({ values: draftOf(properties, item?.values ?? {}) });
    form.transform((data) => ({
        ...(item ? {} : { item_type_id: itemType.id }),
        values: valuesOf(properties, data.values),
    }));

    const setValue = (id: string, value: string | null) => form.setData('values', { ...form.data.values, [id]: value });
    const errorOf = (id: string) => t.message(form.errors[`values.${id}`]);

    const submit = (event: FormEvent<HTMLFormElement>) => {
        event.preventDefault();

        // A number input reports text it can't read as empty, with `badInput`.
        const fields = event.currentTarget.elements;
        const notWhole = properties.filter(({ id, kind }) => {
            if (kind !== 'number') return false;
            const text = form.data.values[id]?.trim() ?? '';
            const input = fields.namedItem(id);

            return (
                (input instanceof HTMLInputElement && input.validity.badInput) ||
                (text !== '' && !Number.isSafeInteger(Number(text)))
            );
        });
        if (notWhole.length > 0) {
            form.clearErrors();
            form.setError(Object.fromEntries(notWhole.map(({ id }) => [`values.${id}`, 'errors.whole_number'])));
            shake();
            return;
        }

        const values = valuesOf(properties, form.data.values);
        const options = {
            preserveScroll: true,
            onSuccess: () => {
                toastItem(item ? 'saved' : 'added', itemType, values, t);
                onSaved();
            },
            onError: (errors: Record<string, string>) => {
                // The type itself has no field: gone since the page loaded, say.
                if (errors.item_type_id) toast.error(t.message(errors.item_type_id));
                shake();
            },
        };

        if (item) form.put(`/items/${item.id}`, options);
        else form.post('/items', options);
    };

    return (
        <form onSubmit={submit} noValidate className="flex min-h-0 flex-1 flex-col">
            <FormDialogBody>
                <FieldGroup>
                    {properties.map((property) => {
                        const error = errorOf(property.id);
                        const fieldId = `item-${property.id}`;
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
                            <Field key={property.id} data-invalid={!!error} className={besideField}>
                                {property.kind === 'boolean' ? (
                                    <FieldLabel id={`${fieldId}-label`} className="@md/field-group:pt-2">
                                        {label}
                                    </FieldLabel>
                                ) : (
                                    <FieldLabel htmlFor={fieldId} className="@md/field-group:pt-2">
                                        {label}
                                    </FieldLabel>
                                )}
                                <PropertyControl
                                    property={property}
                                    id={fieldId}
                                    value={form.data.values[property.id] ?? null}
                                    onChange={(value) => setValue(property.id, value)}
                                    invalid={!!error}
                                />
                                <FieldError className="@md/field-group:col-start-2">{error}</FieldError>
                            </Field>
                        );
                    })}
                </FieldGroup>
            </FormDialogBody>
            <FormDialogFooter>
                <Button
                    type="submit"
                    disabled={form.processing || (!!item && !form.isDirty)}
                    className={shaking.className}
                    onAnimationEnd={shaking.onAnimationEnd}
                >
                    {t(item ? 'common.save' : 'common.add')}
                </Button>
                <DialogClose render={<Button type="button" variant="outline" />}>{t('common.cancel')}</DialogClose>
            </FormDialogFooter>
        </form>
    );
}

/** The field of a property, by its kind. */
function PropertyControl({
    property,
    id,
    value,
    onChange,
    invalid,
}: {
    property: Property;
    id: string;
    value: string | null;
    onChange: (value: string | null) => void;
    invalid: boolean;
}) {
    const t = useTranslation();

    switch (property.kind) {
        case 'long_text':
            return (
                <Textarea
                    id={id}
                    value={value ?? ''}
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
                    value={value ?? ''}
                    onChange={(event) => onChange(event.target.value)}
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
                    value={value ?? ''}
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
