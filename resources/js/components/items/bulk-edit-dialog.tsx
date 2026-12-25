import { toast } from '@ui-sdk/react/toast';
import { type FormEvent, useId, useLayoutEffect, useRef } from 'react';

import { FormDialogBody, FormDialogContent, FormDialogFooter } from '@/components/form-dialog';
import { countForm, countText } from '@/components/items/item-title';
import { useValueFields, ValueField } from '@/components/items/value-field';
import { ruleText } from '@/components/types/rule-sentence';
import { Button } from '@/components/ui/button';
import { Dialog, DialogClose } from '@/components/ui/dialog';
import { Field, FieldDescription, FieldGroup, FieldLabel } from '@/components/ui/field';
import { SegmentedControl, SegmentedControlItem } from '@/components/ui/segmented-control';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { FormLevelContext } from '@/components/values-dialog';
import { useForm } from '@/hooks/use-form';
import { useShake } from '@/hooks/use-shake';
import { useTranslation } from '@/lib/i18n';
import { isUnreadable } from '@/lib/inputs';
import { alreadyLinked, type SelectedItem } from '@/lib/item-selection';
import { type Accepted, acceptedNames, type Draft, draftErrors, draftOf, valuesOf } from '@/lib/item-values';
import { lowercaseName } from '@/lib/text';
import type { ItemType, Property, TypeName } from '@/types';

/** The names that a sentence can hold; more are counted. */
const mostNamed = 3;

type Selected = {
    /** The items selected as they are now: those that are gone leave them while the dialog is open. */
    items: SelectedItem[];
    /** Those of `items`, in the administrators' order. */
    types: ItemType[];
    /** The properties that all of them have. */
    properties: Property[];
    /** Whether the items may be of several types, which only have shared properties in common. */
    mixed: boolean;
};

type Props = Selected & {
    open: boolean;
    /** What the items are called, like the type of the list. */
    kind: Pick<TypeName, 'singular' | 'plural' | 'gender'>;
    nameOf: (item: SelectedItem) => string;
    onOpenChange: (open: boolean) => void;
};

/** Sets one property of several items to the same value, or empties it. */
export function BulkEditDialog({ open, onOpenChange, ...props }: Props) {
    const t = useTranslation();
    const { kind, items, properties } = props;
    const count = items.length;

    return (
        <Dialog open={open} onOpenChange={onOpenChange}>
            {count > 0 && properties.length > 0 && (
                <FormLevelContext value={1}>
                    <FormDialogContent
                        title={t('selection.edit')}
                        description={t(`selection.edit_description_${countForm(kind, count, t)}`, {
                            items: countText(kind, count, t),
                        })}
                    >
                        <BulkEditForm {...props} onSaved={() => onOpenChange(false)} />
                    </FormDialogContent>
                </FormLevelContext>
            )}
        </Dialog>
    );
}

type Action = 'add' | 'replace' | 'empty';

type FormData = { property: string; action: Action; values: Draft; accepted: Accepted };

const actionsOf = ({ multiple }: Property): Action[] => (multiple ? ['add', 'replace', 'empty'] : ['replace', 'empty']);

const typeQuantities: Record<number, 'one' | 'two'> = { 1: 'one', 2: 'two' };

function BulkEditForm({
    items,
    types,
    properties,
    mixed,
    kind,
    nameOf,
    onSaved,
}: Selected & Pick<Props, 'kind' | 'nameOf'> & { onSaved: () => void }) {
    const t = useTranslation();
    const id = useId();
    const { shake, ...shaking } = useShake();
    const formElement = useRef<HTMLFormElement>(null);
    const form = useForm<FormData>({
        property: properties[0].id,
        action: actionsOf(properties[0])[0],
        values: draftOf(properties, {}),
        accepted: [],
    });
    const fields = useValueFields(form);
    const { action, values, accepted } = form.data;
    const property = properties.find((property) => property.id === form.data.property) ?? properties[0];
    // A value is always needed here: another action empties the property.
    const asked = { ...property, required: true };
    const isEmptying = action === 'empty';
    const counted = countText(kind, items.length, t);

    const start = (next: Property) =>
        form.setData((data) => ({
            ...data,
            property: next.id,
            action: actionsOf(next)[0],
            // The items had it in common only once others were gone.
            values: { ...draftOf([next], {}), ...data.values },
        }));
    // The property chosen may be gone, or no longer be common to every item.
    useLayoutEffect(() => {
        if (form.data.property !== property.id) start(property);
    });

    const choose = (chosen: string | null) => {
        const next = properties.find((property) => property.id === chosen);
        if (!next || next.id === property.id) return;
        form.clearErrors();
        start(next);
    };

    /** The sentence of a rule that one of the items would break, from the field of its error: its type and its place. */
    const brokenRule = (field = ''): string | undefined => {
        const [, typeId, position] = field.match(/^rules\.(\w+)\.(\d+)$/) ?? [];
        const type = types.find(({ id }) => id === typeId);
        const rule = type?.validation?.[Number(position)];

        return rule && ruleText(rule, (id) => type?.properties.find((one) => one.id === id)?.label ?? '', t);
    };

    const submit = (event: FormEvent<HTMLFormElement>) => {
        event.preventDefault();
        const { elements } = formElement.current!;
        const errors = isEmptying ? {} : draftErrors([asked], values, (name) => isUnreadable(elements, name), accepted);
        if (Object.keys(errors).length > 0) {
            form.clearErrors();
            form.setError(errors);
            shake();
            return;
        }

        form.transform(
            () =>
                ({
                    ids: items.map(({ id }) => id),
                    property_id: property.id,
                    action,
                    ...(isEmptying
                        ? {}
                        : {
                              value: valuesOf([asked], values)[property.id],
                              accept_format: acceptedNames([asked], values, accepted),
                          }),
                }) as unknown as FormData,
        );
        form.put('/items/bulk', {
            preserveScroll: true,
            onSuccess: () => {
                toast.success(
                    t(`selection.edited_${countForm(kind, items.length, t)}`, {
                        items: counted,
                    }),
                );
                onSaved();
            },
            onError: (errors: Record<string, string>) => {
                // Those of the value show under it. An emptied one has no field.
                const [field, message] = Object.entries(errors)[0] ?? [];
                const broken = brokenRule(field);
                if (broken) {
                    toast.error(t('selection.breaks_rule', { rule: broken }));
                    shake();
                    return;
                }
                if (isEmptying || !field?.startsWith('values.')) toast.error(t.message(message));
                shake();
            },
        });
    };

    const already =
        action === 'add'
            ? alreadyLinked(
                  items,
                  new Map(types.map((type) => [type.id, type])),
                  property.id,
                  valuesOf([asked], values)[property.id],
              )
            : [];
    const alreadyNames =
        already.length > mostNamed ? countText(kind, already.length, t) : t.list(already.map((item) => nameOf(item)));

    return (
        <form ref={formElement} onSubmit={submit} noValidate className="flex min-h-0 flex-1 flex-col">
            <FormDialogBody>
                <FieldGroup>
                    <Field>
                        <FieldLabel id={`${id}-property`}>{t('selection.property')}</FieldLabel>
                        <Select<string>
                            value={property.id}
                            items={properties.map(({ id, label }) => ({ value: id, label }))}
                            onValueChange={choose}
                        >
                            <SelectTrigger aria-labelledby={`${id}-property`} className="w-full">
                                <SelectValue className="block truncate" />
                            </SelectTrigger>
                            <SelectContent alignItemWithTrigger={false} className="w-(--anchor-width)">
                                {properties.map(({ id, label }) => (
                                    <SelectItem key={id} value={id}>
                                        {label}
                                    </SelectItem>
                                ))}
                            </SelectContent>
                        </Select>
                        {mixed && (
                            <FieldDescription>
                                {t(`selection.shared_only_${typeQuantities[types.length] ?? 'other'}`, {
                                    names: t.list(types.map(({ plural }) => lowercaseName(plural.trim()))),
                                })}
                            </FieldDescription>
                        )}
                    </Field>
                    <Field>
                        <FieldLabel id={`${id}-action`}>{t('selection.action')}</FieldLabel>
                        <SegmentedControl<Action>
                            value={action}
                            onValueChange={(action) => action && form.setData((data) => ({ ...data, action }))}
                            aria-labelledby={`${id}-action`}
                            className="flex w-full"
                        >
                            {actionsOf(property).map((action) => (
                                <SegmentedControlItem
                                    key={action}
                                    value={action}
                                    className="flex-1 data-disabled:opacity-50"
                                    disabled={action === 'empty' && property.required}
                                >
                                    {t(`selection.${action}`)}
                                </SegmentedControlItem>
                            ))}
                        </SegmentedControl>
                        {property.required && (
                            <FieldDescription>
                                {t(types.length > 1 ? 'selection.required_by_type' : 'selection.required')}
                            </FieldDescription>
                        )}
                    </Field>
                    {!isEmptying && (
                        <div className="flex flex-col gap-3">
                            <ValueField key={property.id} property={asked} id={`${id}-value`} fields={fields} />
                            {action === 'add' && (
                                <FieldDescription>
                                    {[
                                        t('selection.add_note'),
                                        ...(already.length > 0
                                            ? [
                                                  t(`selection.already_${already.length === 1 ? 'one' : 'other'}`, {
                                                      names: alreadyNames,
                                                  }),
                                              ]
                                            : []),
                                    ].join(' ')}
                                </FieldDescription>
                            )}
                        </div>
                    )}
                </FieldGroup>
            </FormDialogBody>
            <FormDialogFooter>
                <Button type="submit" disabled={form.processing || !form.isDirty} {...shaking}>
                    {t('selection.edit_submit', { items: counted })}
                </Button>
                <DialogClose render={<Button type="button" variant="outline" />}>{t('common.cancel')}</DialogClose>
            </FormDialogFooter>
        </form>
    );
}
