import { isGallery } from '@/lib/galleries';
import type { Translate } from '@/lib/i18n';
import type { Values } from '@/lib/item-header';
import { withSides } from '@/lib/item-links';
import { formatError, isFormatError, maxTextLength, ruleError } from '@/lib/property-rules';
import { typeRuleErrors } from '@/lib/type-rules';
import { addressText, isWebAddress, maxAddressLength, typedUrl } from '@/lib/web-address';
import type { ItemValue, Property, PropertyKind, SavedImage, StoredLink, TypeRule, WebAddress } from '@/types';

/**
 * The value of each field as the form of an item or an entity holds it: the text typed, even for a number, `yes`, `no`
 * or `null` (not set) for a yes/no, both texts of a web address, the id of an entity or of an item or `null`, or a row
 * for each when a property takes several, the other side of a two-way property apart. A gallery has its images, those
 * just sent included.
 */
export type Draft = Record<string, DraftValue>;

export type DraftValue = string | null | AddressDraft | LinkDraft[] | GalleryDraft;

export type AddressDraft = Required<WebAddress>;

/**
 * A row of a property that takes several entities, or several items, by their ids in `entity`: `value` is what it
 * associates with this one, if anything.
 */
export type LinkDraft = { key: string; entity: string; value: string | null };

export type GalleryDraft = { images: SavedImage[] };

export function isGalleryDraft(value: DraftValue): value is GalleryDraft {
    return typeof value === 'object' && value !== null && 'images' in value;
}

/**
 * The values of an item or an entity, as the server sends them and takes them. It sends the images of a gallery, and
 * takes their ids.
 */
export type StoredValues = Record<string, ItemValue | WebAddress | StoredLink[] | SavedImage[] | null>;

/** A link in its full shape, whichever one it's stored in. */
export function readLink(link: StoredLink): { entity: string; value?: ItemValue } {
    return typeof link === 'string' ? { entity: link } : link;
}

/** Whether a property of this kind links to entities or to items: its value is then a list of ids. */
function isLink(kind: PropertyKind): boolean {
    return kind === 'entity' || kind === 'item';
}

function draftOfValue(kind: PropertyKind, value: ItemValue | null | undefined): string | null {
    if (kind === 'boolean') return value === true ? 'yes' : value === false ? 'no' : null;
    if (value === undefined || value === null) return isLink(kind) ? null : '';

    return String(value);
}

function valueOfDraft(kind: PropertyKind, text: string | null): ItemValue | null {
    if (kind === 'boolean') return text === 'yes' ? true : text === 'no' ? false : null;
    if (!text?.trim()) return null;

    return kind === 'number' ? Number(text) : text;
}

/** The address as typed, which the server completes; one without a text or a text without an address isn't empty. */
function addressOfDraft(draft: AddressDraft): WebAddress | null {
    const [url, text] = [draft.url.trim(), draft.text.trim()];
    if (!url && !text) return null;

    return text ? { url, text } : { url };
}

/** A row's key is its position in the item: the same item always makes the same draft. */
export function draftOf(properties: Property[], values: StoredValues): Draft {
    return Object.fromEntries(
        withSides(properties).map(({ id, kind, multiple, link_value }) => {
            const value = values[id];
            if (kind === 'url') return [id, { url: '', text: '', ...(isWebAddress(value) ? value : {}) }];
            if (kind === 'gallery') return [id, { images: isGallery(value) ? value : [] }];
            if (!isLink(kind)) return [id, draftOfValue(kind, typeof value === 'object' ? null : value)];

            const links = (Array.isArray(value) && !isGallery(value) ? value : []).map(readLink);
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
        withSides(properties).map(({ id, kind, link_value }) => {
            const field = draft[id] ?? null;
            if (isWebAddress(field)) return [id, addressOfDraft(field)];
            if (isGalleryDraft(field))
                return [id, field.images.length > 0 ? field.images.map((image) => image.id) : null];
            if (!Array.isArray(field)) {
                const value = valueOfDraft(kind, field);

                return [id, isLink(kind) && value !== null ? [String(value)] : value];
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
    const valuesByKey = (field: DraftValue | undefined): Map<string, DraftValue> =>
        Array.isArray(field)
            ? new Map(field.map((row) => [rowAcceptance(property, row.key), row.value]))
            : new Map<string, DraftValue>([[property, field ?? null]]);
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
 * the wrong format, and nothing else wrong. The errors of a web address are under `values.<property id>.url` and
 * `values.<property id>.text`. The `rules` between the properties add theirs, as `typeRuleErrors` keys them, where a
 * value has none of its own.
 */
export function draftErrors(
    properties: Property[],
    draft: Draft,
    unreadable: (name: string) => boolean,
    accepted: Accepted = [],
    rules: TypeRule[] | null = null,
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

        const error = typeof value === 'object' ? undefined : ruleError(rules, value);

        return error && !(isFormatError(error) && acceptedHere.has(name)) ? [[`values.${name}`, error]] : [];
    };

    const own = Object.fromEntries(
        properties.flatMap((property) => {
            const value = values[property.id];
            if (isWebAddress(value)) return addressErrors(property.id, value);
            const { link_value: linkValue } = property;
            const rows = Array.isArray(value) && !isGallery(value) ? value.map(readLink) : [];
            const ofRows = linkValue
                ? rows.flatMap((link, row) => check(linkInputName(property.id, row), linkValue, link.value))
                : [];

            return [...check(property.id, property, value), ...ofRows];
        }),
    );

    return { ...typeRuleErrors(rules, properties, values, unreadable), ...own };
}

function addressErrors(property: string, { url: typed, text = '' }: WebAddress): [string, string][] {
    const url = typedUrl(typed);
    const checks: [keyof WebAddress, boolean, string][] = [
        ['url', !typed, 'errors.required'],
        ['url', !!typed && !url, 'errors.url'],
        ['url', !!url && url.href.length > maxAddressLength, 'errors.too_long'],
        // Characters as the server counts them, not UTF-16 units.
        ['text', Array.from(text).length > maxTextLength, 'errors.too_long'],
    ];

    return checks.flatMap(([part, isWrong, error]) => (isWrong ? [[`values.${property}.${part}`, error]] : []));
}

/** A value as a card shows it, without the link of a web address: see `ShownValue`. */
export function shownValue(value: Values[string], t: Translate): string {
    if (isWebAddress(value)) return addressText(value);
    if (typeof value === 'boolean') return t(value ? 'common.yes' : 'common.no');

    return String(value);
}
