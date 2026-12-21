import { fieldsUnder } from '@/lib/field-errors';
import type { TranslationKey } from '@/lib/i18n';

/** The server's errors that refuse a change of the properties because of what is saved, not because of a value. */
const refusals = [
    'errors.property_in_use',
    'errors.property_has_several',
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

/** The fields of every error about the properties: the list's own, and those of its entries. */
export function propertiesErrorFields<E extends object>(errors: E): (keyof E & string)[] {
    return fieldsUnder(Object.keys(errors), 'properties') as (keyof E & string)[];
}

/** Clears every error about the properties, which the list shows as its own, once the list has changed. */
export function clearPropertiesErrors<E extends object>(form: {
    errors: E;
    clearErrors: (...fields: (keyof E & string)[]) => void;
}) {
    const fields = propertiesErrorFields(form.errors);
    // With no field, Inertia's `clearErrors` would clear every error of the form.
    if (fields.length > 0) form.clearErrors(...fields);
}
