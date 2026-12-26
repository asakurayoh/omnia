import { AddressField } from '@/components/items/address-field';
import { GalleryField } from '@/components/items/gallery-field';
import { EntityRows } from '@/components/items/entity-rows';
import { PropertyControl } from '@/components/items/property-control';
import { isRefused, ValueError, type ValueProblem } from '@/components/items/value-error';
import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { useTranslation } from '@/lib/i18n';
import {
    type Accepted,
    type Draft,
    type DraftValue,
    isGalleryDraft,
    linkInputName,
    rowAcceptance,
    stillAccepted,
    valuesOf,
} from '@/lib/item-values';
import { defaultImages, formatError, isFormatError } from '@/lib/property-rules';
import { requiredByRules, ruleErrorsClearedBy, ruleErrorsOf } from '@/lib/type-rules';
import { cn, describedByAll } from '@/lib/utils';
import { isWebAddress } from '@/lib/web-address';
import type { EntityType, ItemType, Property, PropertyRules } from '@/types';

type ValuesData = { values: Draft; accepted: Accepted };

/** What the fields need of a form that holds values, whatever else it holds. */
type FormHandle<Data extends ValuesData> = {
    data: Data;
    setData: (change: (data: Data) => Data) => void;
    errors: object;
    clearErrors: (field: `values.${string}`) => void;
    setError: (field: `values.${string}`, error: string) => void;
};

export type ValueFields = {
    valueOf: (property: string) => DraftValue;
    setValue: (property: string, value: DraftValue) => void;
    errorOf: (field: string) => string | undefined;
    clearError: (field: string) => void;
    /** Whether the property has a value to fill in: it's required, or a rule requires it for now. */
    isRequired: (property: Property) => boolean;
    /** The errors, by field, of the rules that tie it to others: they show at the top of the form. */
    ruleErrorsOf: (property: string) => string[];
    problemOf: (
        field: string,
        acceptance: string,
        rules: PropertyRules | null | undefined,
        value: DraftValue,
    ) => ValueProblem | undefined;
};

/** The id of the message of a rule at the top of a form, for the fields that it turns red. */
export function ruleErrorId(form: string, field: string): string {
    return `${form}-${field}`;
}

/**
 * The values of a form, their errors and the formats it accepts them without, for its fields. `type` has the rules
 * between its properties, if the form has them all.
 */
export function useValueFields<Data extends ValuesData>(
    form: FormHandle<Data>,
    type?: Pick<ItemType | EntityType, 'properties' | 'validation'>,
): ValueFields {
    const t = useTranslation();
    const { properties = [], validation: rules = null } = type ?? {};
    const required = requiredByRules(rules, rules ? valuesOf(properties, form.data.values) : {});
    const errors = form.errors as Record<string, string | undefined>;
    /** Those of the rules that the property is in, which may show at the top or under other fields. */
    const clearRuleErrors = (id: string) => {
        for (const field of ruleErrorsClearedBy(id, rules, properties, errors)) {
            // `rules.<position>` isn't in the data of the form, which Inertia types the errors by.
            form.clearErrors(field as `values.${string}`);
        }
    };

    // Given a function, Inertia keeps the chosen file itself rather than a copy.
    const setValue: ValueFields['setValue'] = (id, value) => {
        form.setData((data) => ({
            ...data,
            values: { ...data.values, [id]: value },
            accepted: stillAccepted(data.accepted, id, data.values[id], value),
        }));
        clearRuleErrors(id);
    };
    /** By the id of a property, followed by the position of the row for a value associated with an entity. */
    const errorOf = (field: string) => errors[`values.${field}`];
    const clearError = (field: string) => {
        if (errorOf(field)) form.clearErrors(`values.${field}`);
        clearRuleErrors(field);
    };
    /**
     * What is wrong with a value: the error of its `field`, or the format it was accepted without, whose `acceptance` is
     * its name in `Accepted`.
     */
    const problemOf: ValueFields['problemOf'] = (field, acceptance, rules, value) => {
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

    return {
        valueOf: (id) => form.data.values[id] ?? null,
        setValue,
        errorOf,
        clearError,
        isRequired: (property) => property.required || required.has(property.id),
        ruleErrorsOf: (id) => ruleErrorsOf(id, rules, errors),
        problemOf,
    };
}

/**
 * In a form without an image, from the container width of a field group up, a label sits at the left of its field, its
 * error under the field.
 */
const besideField =
    '@md/field-group:grid @md/field-group:grid-cols-[10rem_minmax(0,1fr)] @md/field-group:gap-x-4 @md/field-group:gap-y-2';

/** The field of a property in a form, by its kind, with its label and its error. */
export function ValueField({
    property,
    id,
    fields,
    beside,
    gallery,
    form = '',
}: {
    property: Property;
    id: string;
    fields: ValueFields;
    /** The form it's in, which the ids of the messages at its top start with. */
    form?: string;
    /** Whether the label sits at the left of the field where there is room. */
    beside?: boolean;
    /** What a gallery needs: the address of what has its saved images, and to tell the form that one is on its way. */
    gallery?: { path: string; onSending: (property: string, sending: boolean) => void };
}) {
    const t = useTranslation();
    const { setValue, errorOf, clearError, problemOf } = fields;
    const value = fields.valueOf(property.id);
    const problem = problemOf(property.id, property.id, property.rules, value);
    const ruleErrors = fields.ruleErrorsOf(property.id);
    const invalid = isRefused(problem) || ruleErrors.length > 0;
    const describedBy = describedByAll(...ruleErrors.map((field) => ruleErrorId(form, field)));
    const required = fields.isRequired(property);
    const images = isGalleryDraft(value) ? value.images : [];
    const most = property.rules?.max_images ?? defaultImages;
    /** The images that the server no longer has, by their position. */
    const goneRows = images.flatMap((_, row) => (errorOf(`${property.id}.${row}`) ? [row] : []));

    return (
        <Field data-invalid={invalid} className={cn(beside && besideField)}>
            <div className={cn('flex flex-wrap items-baseline gap-x-1.5', beside && '@md/field-group:pt-2')}>
                <FieldLabel
                    id={`${id}-label`}
                    htmlFor={property.kind === 'boolean' || property.kind === 'gallery' ? undefined : id}
                    required={required}
                >
                    {property.label}
                </FieldLabel>
                {property.kind === 'gallery' && (
                    <span className="text-muted-foreground text-sm">
                        – {t('gallery.count', { count: images.length, most })}
                    </span>
                )}
            </div>
            {property.kind === 'gallery' ? (
                <GalleryField
                    id={id}
                    images={images}
                    most={most}
                    path={gallery?.path ?? ''}
                    onChange={(images) => {
                        for (const row of goneRows) clearError(`${property.id}.${row}`);
                        setValue(property.id, { images });
                    }}
                    onSending={(sending) => gallery?.onSending(property.id, sending)}
                    required={required}
                    invalid={invalid || goneRows.length > 0}
                    describedBy={describedBy}
                    goneRows={goneRows}
                />
            ) : Array.isArray(value) ? (
                <EntityRows
                    property={property}
                    required={required}
                    describedBy={describedBy}
                    id={id}
                    rows={value}
                    onChange={(rows) => setValue(property.id, rows)}
                    invalid={invalid}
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
                    id={id}
                    required={required}
                    invalid={ruleErrors.length > 0}
                    describedBy={describedBy}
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
                    property={{ ...property, kind: property.kind, links: property }}
                    id={id}
                    required={required}
                    describedBy={describedBy}
                    name={property.id}
                    value={isWebAddress(value) || isGalleryDraft(value) ? null : value}
                    onChange={(changed) => setValue(property.id, changed)}
                    onEdit={() => clearError(property.id)}
                    invalid={invalid}
                />
            )}
            {goneRows.length > 0 && (
                <FieldError className={cn(beside && '@md/field-group:col-start-2')}>
                    {t.message(errorOf(`${property.id}.${goneRows[0]}`))}
                </FieldError>
            )}
            {/* `AddressField` shows its own. */}
            {property.kind !== 'url' && (
                <ValueError problem={problem} id={id} className={cn(beside && '@md/field-group:col-start-2')} />
            )}
        </Field>
    );
}
