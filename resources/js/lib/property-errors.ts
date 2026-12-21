import type { TranslationKey } from '@/lib/i18n';

/** The server's errors that refuse a change of the properties because of what is saved, not because of a value. */
const refusals = ['errors.property_in_use', 'errors.header_title_emptied'] as const satisfies TranslationKey[];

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
    const entries = Object.entries(errors).filter(
        (entry): entry is [string, string] =>
            !!entry[1] && (entry[0] === 'properties' || entry[0].startsWith('properties.')),
    );
    const others = entries.filter(([, message]) => !isRefusal(message));

    return {
        error: others.find(([field]) => field === 'properties')?.[1] ?? others[0]?.[1],
        refusal: entries.map(([, message]) => message).find(isRefusal),
    };
}
