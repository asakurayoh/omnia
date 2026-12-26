import { AddressField } from '@/components/items/address-field';
import { EntityRows } from '@/components/items/entity-rows';
import { PropertyControl } from '@/components/items/property-control';
import { isRefused, ValueError, type ValueProblem } from '@/components/items/value-error';
import { Field, FieldLabel } from '@/components/ui/field';
import { useTranslation } from '@/lib/i18n';
import {
    type Accepted,
    type Draft,
    type DraftValue,
    linkInputName,
    rowAcceptance,
    stillAccepted,
} from '@/lib/item-values';
import { formatError, isFormatError } from '@/lib/property-rules';
import { cn } from '@/lib/utils';
import { isWebAddress } from '@/lib/web-address';
import type { Property, PropertyRules } from '@/types';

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
    problemOf: (
        field: string,
        acceptance: string,
        rules: PropertyRules | null | undefined,
        value: DraftValue,
    ) => ValueProblem | undefined;
};

/** The values of a form, their errors and the formats it accepts them without, for its fields. */
export function useValueFields<Data extends ValuesData>(form: FormHandle<Data>): ValueFields {
    const t = useTranslation();

    // Given a function, Inertia keeps the chosen file itself rather than a copy.
    const setValue: ValueFields['setValue'] = (id, value) =>
        form.setData((data) => ({
            ...data,
            values: { ...data.values, [id]: value },
            accepted: stillAccepted(data.accepted, id, data.values[id], value),
        }));
    /** By the id of a property, followed by the position of the row for a value associated with an entity. */
    const errorOf = (field: string) => (form.errors as Record<string, string | undefined>)[`values.${field}`];
    const clearError = (field: string) => {
        if (errorOf(field)) form.clearErrors(`values.${field}`);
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

    return { valueOf: (id) => form.data.values[id] ?? null, setValue, errorOf, clearError, problemOf };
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
}: {
    property: Property;
    id: string;
    fields: ValueFields;
    /** Whether the label sits at the left of the field where there is room. */
    beside?: boolean;
}) {
    const t = useTranslation();
    const { setValue, errorOf, clearError, problemOf } = fields;
    const value = fields.valueOf(property.id);
    const problem = problemOf(property.id, property.id, property.rules, value);

    return (
        <Field data-invalid={isRefused(problem)} className={cn(beside && besideField)}>
            <FieldLabel
                id={`${id}-label`}
                htmlFor={property.kind === 'boolean' ? undefined : id}
                className={cn(beside && '@md/field-group:pt-2')}
            >
                <span>
                    {property.label}
                    {!property.required && (
                        <>
                            {' '}
                            <span className="text-muted-foreground font-normal">– {t('common.optional')}</span>
                        </>
                    )}
                </span>
            </FieldLabel>
            {Array.isArray(value) ? (
                <EntityRows
                    property={property}
                    id={id}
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
                    id={id}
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
                    id={id}
                    name={property.id}
                    value={isWebAddress(value) ? null : value}
                    onChange={(changed) => setValue(property.id, changed)}
                    onEdit={() => clearError(property.id)}
                    invalid={isRefused(problem)}
                />
            )}
            {/* `AddressField` shows its own. */}
            {property.kind !== 'url' && (
                <ValueError problem={problem} id={id} className={cn(beside && '@md/field-group:col-start-2')} />
            )}
        </Field>
    );
}
