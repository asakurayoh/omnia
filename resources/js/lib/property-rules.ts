import type { TranslationKey } from '@/lib/i18n';
import { type IsbnRanges, splitIsbn } from '@/lib/isbn';
import type { DatePrecision, ItemValue, PropertyKind, PropertyRules, TextFormat } from '@/types';

/**
 * What the values of a property must respect, checked before the form is sent and applied when a value is shown. The
 * server has the last word, with the same rules, in `src/models/rules.rs`; the formats of both run the cases of
 * `tests/fixtures/text-formats.json`.
 */

/** The errors of a text that isn't in its format: the only ones a user may save a value despite. */
const formatErrors = {
    isbn: 'errors.isbn',
    barcode: 'errors.barcode',
} as const satisfies Record<TextFormat, TranslationKey>;

export function isFormatError(message: string | undefined): boolean {
    return Object.values(formatErrors).some((error) => error === message);
}

/** The most characters of a text, as `TEXT_LENGTH` in `src/models/property.rs`. */
export const maxTextLength = 255;

/**
 * Stands for a hyphen that a card shows but that isn't copied: see `UncopiedHyphens`. A private-use character, which no
 * text has.
 */
export const uncopiedHyphen = '\ue000';

/** Digits, each multiplied by its weight, whose sum must be a multiple of `modulus`. */
function checks(digits: number[], weightOf: (fromTheRight: number) => number, modulus: number): boolean {
    const sum = digits.reduce((total, digit, index) => total + digit * weightOf(digits.length - 1 - index), 0);

    return sum % modulus === 0;
}

function isIsbn10(text: string): boolean {
    const digits = Array.from(text, (character) => (character === 'X' ? 10 : Number(character)));

    return /^\d{9}[\dX]$/.test(text) && checks(digits, (position) => position + 1, 11);
}

/** An ISBN-13, a UPC or an EAN. */
function isGtin(text: string): boolean {
    return checks(Array.from(text, Number), (position) => (position % 2 === 0 ? 1 : 3), 10);
}

/** The text without its spaces and hyphens, as it's stored, or `null` when it isn't in the format. */
export function normalizeText(format: TextFormat, text: string): string | null {
    const compact = text.replace(/[\s\-\u2010\u2011\u2013]/g, '').replaceAll('x', 'X');
    const isValid =
        format === 'isbn'
            ? isIsbn10(compact) || (/^97[89]\d{10}$/.test(compact) && isGtin(compact))
            : /^(\d{8}|\d{12,13})$/.test(compact) && isGtin(compact);

    return isValid ? compact : null;
}

/**
 * The text in its format, or as it is when it isn't in the format. `hyphen` separates the parts of an ISBN, where
 * `ranges` put it; an ISBN whose range they don't have shows without any.
 */
export function showText(
    format: TextFormat | null | undefined,
    text: string,
    ranges: IsbnRanges,
    hyphen = '-',
): string {
    const normalized = format ? normalizeText(format, text) : null;
    if (normalized === null) return text;
    const parts = format === 'isbn' ? splitIsbn(normalized, ranges) : null;

    return parts?.join(hyphen) ?? normalized;
}

/** The error of a value that isn't in the format of its property. */
export function formatError(rules: PropertyRules | null | undefined, value: unknown): TranslationKey | undefined {
    if (!rules?.format || typeof value !== 'string' || !value.trim()) return undefined;

    return normalizeText(rules.format, value) === null ? formatErrors[rules.format] : undefined;
}

/** A message with parameters, as the server sends it: see `t.message`. */
function outside(min: number | null | undefined, max: number | null | undefined): string {
    const has = (limit: number | null | undefined) => limit !== null && limit !== undefined;
    if (has(min) && has(max)) return `errors.between?min=${min}&max=${max}`;

    return has(min) ? `errors.at_least?min=${min}` : `errors.at_most?max=${max}`;
}

function lengthMessage(key: 'errors.min_length' | 'errors.max_length', count: number): string {
    return `${key}_${count === 1 ? 'one' : 'other'}?count=${count}`;
}

/** The error of a value, not empty, that breaks the rules of its property. */
export function ruleError(rules: PropertyRules | null | undefined, value: ItemValue): string | undefined {
    if (!rules) return undefined;

    const { min, max, min_length: shortest, max_length: longest } = rules;
    if (typeof value === 'number') {
        return value < (min ?? value) || value > (max ?? value) ? outside(min, max) : undefined;
    }
    if (typeof value !== 'string') return undefined;

    // Characters as the server counts them, not UTF-16 units.
    const length = Array.from(value.trim()).length;
    if (shortest && length < shortest) return lengthMessage('errors.min_length', shortest);
    if (longest && length > longest) return lengthMessage('errors.max_length', longest);

    return formatError(rules, value);
}

/** The most images of a gallery, unless its administrator says otherwise, and the highest limit they can choose. */
export const defaultImages = 10;
const mostImages = 50;

export type LimitName = 'min_length' | 'max_length' | 'min' | 'max' | 'max_images';

/** The rules as their fields hold them: the text typed, even for a number. */
export type RulesDraft = { format: TextFormat | null; precision: DatePrecision | null } & Record<LimitName, string>;

export function rulesDraftOf(rules: PropertyRules | null | undefined): RulesDraft {
    const text = (limit: number | null | undefined) => String(limit ?? '');

    return {
        format: rules?.format ?? null,
        precision: rules?.precision ?? null,
        min_length: text(rules?.min_length),
        max_length: text(rules?.max_length),
        min: text(rules?.min),
        max: text(rules?.max),
        max_images: text(rules?.max_images ?? defaultImages),
    };
}

/** The limits that a property of this kind can have, the lowest first: a format leaves none to a text. */
export function limitsOf(kind: PropertyKind, format: TextFormat | null): LimitName[] | null {
    if (kind === 'gallery') return ['max_images'];
    if (kind === 'number') return ['min', 'max'];

    return kind === 'long_text' || (kind === 'text' && !format) ? ['min_length', 'max_length'] : null;
}

/** The rules of a property of this kind, without those of the others; `null` without any. A gallery always has one. */
export function rulesOf(kind: PropertyKind, draft: RulesDraft): PropertyRules | null {
    const rules: PropertyRules = {
        ...(kind === 'text' && draft.format && { format: draft.format }),
        ...(kind === 'date' && draft.precision && { precision: draft.precision }),
        ...(kind === 'gallery' && { max_images: defaultImages }),
    };
    for (const name of limitsOf(kind, draft.format) ?? []) {
        if (draft[name].trim()) rules[name] = Number(draft[name]);
    }

    return Object.keys(rules).length > 0 ? rules : null;
}

/**
 * The errors of the rules of a property of this kind. A number input reports text it can't read as empty: `unreadable`
 * tells which ones hold such text.
 */
export function rulesErrors(
    kind: PropertyKind,
    draft: RulesDraft,
    unreadable: (name: LimitName) => boolean,
): Partial<Record<LimitName, string>> {
    const names = limitsOf(kind, draft.format);
    if (!names) return {};

    const rules = rulesOf(kind, draft) ?? {};
    const longest = kind === 'text' ? maxTextLength : kind === 'gallery' ? mostImages : undefined;
    const errors: Partial<Record<LimitName, string>> = {};
    for (const name of names) {
        const limit = rules[name];
        if (unreadable(name) || (typeof limit === 'number' && !Number.isSafeInteger(limit))) {
            errors[name] = 'errors.whole_number';
        } else if (kind !== 'number' && typeof limit === 'number' && (limit < 1 || limit > (longest ?? limit))) {
            errors[name] = outside(1, longest);
        }
    }

    const [lowest, highest] = names;
    if (highest && Object.keys(errors).length === 0 && (rules[lowest] ?? -Infinity) > (rules[highest] ?? Infinity)) {
        errors[lowest] = 'errors.min_above_max';
    }

    return errors;
}

export function sameRules(a: PropertyRules | null | undefined, b: PropertyRules | null | undefined): boolean {
    return (['format', 'min_length', 'max_length', 'min', 'max', 'precision', 'max_images'] as const).every(
        (name) => (a?.[name] ?? null) === (b?.[name] ?? null),
    );
}
