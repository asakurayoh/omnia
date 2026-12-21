import type { Translate, TranslationKey } from '@/lib/i18n';
import type { Values } from '@/lib/item-header';
import type { ItemValue, Property } from '@/types';

/**
 * The value of each field as the form of an item or an entity holds it: the text typed, even for a number,
 * `yes`, `no` or `null` (not set) for a yes/no, and the ids of the entities it links to, in their order.
 */
export type Draft = Record<string, DraftValue>;

export type DraftValue = string | string[] | null;

export function draftOf(properties: Property[], values: Record<string, ItemValue | string[]>): Draft {
    return Object.fromEntries(
        properties.map(({ id, kind }) => {
            const value = values[id];
            if (kind === 'entity') return [id, Array.isArray(value) ? value : []];
            if (kind === 'boolean') return [id, value === true ? 'yes' : value === false ? 'no' : null];

            return [id, value === undefined ? '' : String(value)];
        }),
    );
}

/** The values as the server takes them: `null` when empty, numbers as numbers, yes/no as booleans, entities as lists. */
export function valuesOf(properties: Property[], draft: Draft): Record<string, ItemValue | string[] | null> {
    return Object.fromEntries(
        properties.map(({ id, kind }) => {
            const text = draft[id];
            if (Array.isArray(text)) return [id, text.length > 0 ? text : null];
            if (kind === 'boolean') return [id, text === 'yes' ? true : text === 'no' ? false : null];
            if (!text?.trim()) return [id, null];

            return [id, kind === 'number' ? Number(text) : text];
        }),
    );
}

/**
 * What the form checks before sending, keyed `values.<property id>` like the server's errors, so that they all show at
 * once: a whole number in a number field, then a value in a required field, empty as the server sees it. A number
 * input reports text it can't read as empty: `unreadable` tells which ones hold such text.
 */
export function draftErrors(
    properties: Property[],
    draft: Draft,
    unreadable: (id: string) => boolean,
): Record<string, TranslationKey> {
    const values = valuesOf(properties, draft);

    return Object.fromEntries(
        properties.flatMap(({ id, kind, required }): [string, TranslationKey][] => {
            const value = values[id];
            if (kind === 'number' && (unreadable(id) || (value !== null && !Number.isSafeInteger(value)))) {
                return [[`values.${id}`, 'errors.whole_number']];
            }
            if (required && value === null) return [[`values.${id}`, 'errors.required']];

            return [];
        }),
    );
}

/** A value as a card shows it. */
export function shownValue(value: Values[string], t: Translate): string {
    if (typeof value === 'boolean') return t(value ? 'common.yes' : 'common.no');

    return String(value);
}
