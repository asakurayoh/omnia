import { errorsUnder, fieldsUnder } from '@/lib/field-errors';
import type { TranslationKey } from '@/lib/i18n';

/** The server's errors that refuse a change of the properties because of what is saved, not because of a value. */
const refusals = [
    'errors.property_in_use',
    'errors.property_has_several',
    'errors.property_precision',
    'errors.property_linked',
    'errors.property_links_to_type',
    'errors.header_title_emptied',
] as const satisfies TranslationKey[];

type RefusalKey = (typeof refusals)[number];

const isRefusal = (message: string): message is RefusalKey => (refusals as readonly string[]).includes(message);

export type PropertiesErrors = {
    /** The error to show under the list: about the list itself, or about the first property the server refused. */
    error?: string;
    /** The refusal to show in a dialog. */
    refusal?: RefusalKey;
};

/** Splits the server's errors about the properties into the refusal to show in a dialog and the error to show under the list. */
export function propertiesErrors(errors: Record<string, string | undefined>): PropertiesErrors {
    const entries = propertiesErrorFields(errors).flatMap((field): [string, string][] => {
        const message = errors[field];

        return message ? [[field, message]] : [];
    });
    const others = entries.filter(([, message]) => !isRefusal(message));

    return {
        error: others.find(([field]) => field === 'properties')?.[1] ?? others[0]?.[1],
        refusal: entries.map(([, message]) => message).find(isRefusal),
    };
}

/** The fields of every error about the properties: the list's own, those of its entries, and those of the rules. */
export function propertiesErrorFields<E extends object>(errors: E): (keyof E & string)[] {
    const fields = Object.keys(errors);

    return [...fieldsUnder(fields, 'properties'), ...fieldsUnder(fields, 'validation')] as (keyof E & string)[];
}

/** What the items or the headers of the types that share a property prevent, by its field. */
export type SharedRefusal = { field: (typeof refusedFields)[number]; message: string };

/** The precision of a property, and that of what it associates with its entities. */
const precisionFields = ['rules.precision', 'link_value.rules.precision'] as const;

export type PrecisionField = (typeof precisionFields)[number];

const refusedFields = [
    'kind',
    'entity_type_id',
    'two_way',
    'other_label',
    'linked_item_types',
    'multiple',
    ...precisionFields,
] as const;

export function isPrecisionField(field: SharedRefusal['field']): field is PrecisionField {
    return precisionFields.some((precision) => precision === field);
}

export type SharedErrors = {
    /** The errors to show under the fields. */
    fields: Record<string, string>;
    /** The refusal to show in a dialog. */
    refusal?: SharedRefusal;
    /** How many items would lose the values associated with their entities: it asks before it sends the change again. */
    losingValues?: number;
};

/** Sorts the server's errors about a shared property, whose refusals name the types that prevent the change. */
export function sharedErrors(errors: Record<string, string>): SharedErrors {
    const entries = Object.entries(errorsUnder(errors, 'property'));
    const refused = refusedFields.flatMap((field) =>
        entries
            .filter(([name, message]) => name === field && message.startsWith('errors.shared_property_'))
            .map(([, message]) => ({ field, message })),
    );

    return {
        fields: Object.fromEntries(entries.filter(([field]) => !refused.some((refusal) => refusal.field === field))),
        refusal: refused[0],
        losingValues: errors.link_values ? Number(errors.link_values) : undefined,
    };
}
