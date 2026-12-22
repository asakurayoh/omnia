import type { Translate } from '@/lib/i18n';
import type { Values } from '@/lib/item-header';
import { formatError, isFormatError, ruleError } from '@/lib/property-rules';
import type { ItemValue, Property, PropertyKind, StoredLink } from '@/types';

/**
 * The value of each field as the form of an item or an entity holds it: the text typed, even for a number, `yes`, `no`
 * or `null` (not set) for a yes/no, the id of an entity or `null`, or a row for each entity when a property takes
 * several.
 */
export type Draft = Record<string, DraftValue>;

export type DraftValue = string | null | LinkDraft[];

/** A row of a property that takes several entities: `value` is what it associates with this one, if anything. */
export type LinkDraft = { key: string; entity: string; value: string | null };

/** The values of an item or an entity, as the server sends them and takes them. */
export type StoredValues = Record<string, ItemValue | StoredLink[] | null>;

/** A link in its full shape, whichever one it's stored in. */
export function readLink(link: StoredLink): { entity: string; value?: ItemValue } {
    return typeof link === 'string' ? { entity: link } : link;
}

function draftOfValue(kind: PropertyKind, value: ItemValue | null | undefined): string | null {
    if (kind === 'boolean') return value === true ? 'yes' : value === false ? 'no' : null;
    if (value === undefined || value === null) return kind === 'entity' ? null : '';

    return String(value);
}

function valueOfDraft(kind: PropertyKind, text: string | null): ItemValue | null {
    if (kind === 'boolean') return text === 'yes' ? true : text === 'no' ? false : null;
    if (!text?.trim()) return null;

    return kind === 'number' ? Number(text) : text;
}

/** A row's key is its position in the item: the same item always makes the same draft. */
export function draftOf(properties: Property[], values: StoredValues): Draft {
    return Object.fromEntries(
        properties.map(({ id, kind, multiple, link_value }) => {
            const value = values[id];
            if (kind !== 'entity') return [id, draftOfValue(kind, Array.isArray(value) ? null : value)];

            const links = (Array.isArray(value) ? value : []).map(readLink);
            if (!multiple) return [id, draftOfValue(kind, links[0]?.entity)];

            return [
                id,
                links.map((link, index) => ({
                    key: String(index),
                    entity: link.entity,
                    value: link_value ? draftOfValue(link_value.kind, link.value) : null,
                })),
            ];
        }),
    );
}

/** The values as the server takes them: `null` when empty, numbers and yes/no as such, entities as lists. */
export function valuesOf(properties: Property[], draft: Draft): StoredValues {
    return Object.fromEntries(
        properties.map(({ id, kind, link_value }) => {
            const field = draft[id] ?? null;
            if (!Array.isArray(field)) {
                const value = valueOfDraft(kind, field);

                return [id, kind === 'entity' && value !== null ? [String(value)] : value];
            }
            if (field.length === 0) return [id, null];

            return [
                id,
                field.map((row): StoredLink => {
                    if (!link_value) return row.entity;
                    const value = valueOfDraft(link_value.kind, row.value);

                    return value === null ? { entity: row.entity } : { entity: row.entity, value };
                }),
            ];
        }),
    );
}

/** The name of the value of a row, as the server has it, and of the input of its number, for `draftErrors`. */
export function linkInputName(property: string, row: number): string {
    return `${property}.${row}`;
}

/**
 * The values to save even if they aren't in the format of their property: a property id or, for a value associated with
 * an entity, what `rowAcceptance` gives, which follows its row when others are removed.
 */
export type Accepted = string[];

export function rowAcceptance(property: string, rowKey: string): string {
    return `${property}:${rowKey}`;
}

/** What a form starts with: the values saved despite their format, or before their property had one. */
export function acceptedOf(properties: Property[], draft: Draft): Accepted {
    return properties.flatMap(({ id, rules, link_value: linkValue }) => {
        const field = draft[id];
        if (!Array.isArray(field)) return formatError(rules, field) ? [id] : [];

        return field.filter((row) => formatError(linkValue?.rules, row.value)).map((row) => rowAcceptance(id, row.key));
    });
}

/** What is still accepted once the property's field goes from `before` to `after`: not a value that changed. */
export function stillAccepted(
    accepted: Accepted,
    property: string,
    before: DraftValue | undefined,
    after: DraftValue,
): Accepted {
    const valuesByKey = (field: DraftValue | undefined): Map<string, string | null> =>
        Array.isArray(field)
            ? new Map(field.map((row) => [rowAcceptance(property, row.key), row.value]))
            : new Map([[property, field ?? null]]);
    const [old, current] = [valuesByKey(before), valuesByKey(after)];

    return accepted.filter((key) => !old.has(key) || (current.has(key) && current.get(key) === old.get(key)));
}

/** The accepted values as the server names them, like its errors. */
export function acceptedNames(properties: Property[], draft: Draft, accepted: Accepted): string[] {
    return properties.flatMap(({ id }) => {
        const field = draft[id];
        if (!Array.isArray(field)) return accepted.includes(id) ? [id] : [];

        return field.flatMap(({ key }, row) =>
            accepted.includes(rowAcceptance(id, key)) ? [linkInputName(id, row)] : [],
        );
    });
}

/**
 * What the form checks before sending, keyed `values.<property id>` like the server's errors, or `values.<property
 * id>.<row>` for a value associated with an entity, so that they all show at once: a whole number in a number field,
 * then a value in a required field, empty as the server sees it, then the rules of the property. A number input reports
 * text it can't read as empty: `unreadable` tells, by name, which ones hold such text. A value in `accepted` may have
 * the wrong format, and nothing else wrong.
 */
export function draftErrors(
    properties: Property[],
    draft: Draft,
    unreadable: (name: string) => boolean,
    accepted: Accepted = [],
): Record<string, string> {
    const values = valuesOf(properties, draft);
    const acceptedHere = new Set(acceptedNames(properties, draft, accepted));
    const check = (
        name: string,
        { kind, required, rules }: Pick<Property, 'kind' | 'required' | 'rules'>,
        value: StoredValues[string] | undefined,
    ): [string, string][] => {
        const isEmpty = value === null || value === undefined;
        if (kind === 'number' && (unreadable(name) || (!isEmpty && !Number.isSafeInteger(value)))) {
            return [[`values.${name}`, 'errors.whole_number']];
        }

        if (isEmpty) return required ? [[`values.${name}`, 'errors.required']] : [];

        const error = Array.isArray(value) ? undefined : ruleError(rules, value);

        return error && !(isFormatError(error) && acceptedHere.has(name)) ? [[`values.${name}`, error]] : [];
    };

    return Object.fromEntries(
        properties.flatMap((property) => {
            const value = values[property.id];
            const { link_value: linkValue } = property;
            const rows = Array.isArray(value) ? value.map(readLink) : [];
            const ofRows = linkValue
                ? rows.flatMap((link, row) => check(linkInputName(property.id, row), linkValue, link.value))
                : [];

            return [...check(property.id, property, value), ...ofRows];
        }),
    );
}

/** A value as a card shows it. */
export function shownValue(value: Values[string], t: Translate): string {
    if (typeof value === 'boolean') return t(value ? 'common.yes' : 'common.no');

    return String(value);
}
