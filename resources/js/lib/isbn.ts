/**
 * Where the hyphens of an ISBN go, by registration group, like `978-2`: the first number of each range, on 7 digits,
 * and the length of its publishers, 0 when it isn't assigned. The server keeps the table and splits an ISBN the same
 * way, in `src/models/isbn.rs`; both run the cases of `tests/fixtures/text-formats.json`.
 */
export type IsbnRanges = Record<string, [first: number, publisherLength: number][]>;

/**
 * The parts of an ISBN of 10 or 13 digits, as it's stored, or `null` when the table doesn't have its range or the
 * agency hasn't assigned it.
 */
export function splitIsbn(isbn: string, ranges: IsbnRanges): string[] | null {
    const prefix = isbn.slice(0, -10);
    const digits = isbn.slice(-10, -1);
    const check = isbn.slice(-1);

    const rangesOf = (group: string) => ranges[`${prefix || '978'}-${group}`];
    const group = [1, 2, 3, 4, 5].map((length) => digits.slice(0, length)).find(rangesOf);
    if (!group) return null;

    const rest = digits.slice(group.length);
    const number = Number(rest.slice(0, 7).padEnd(7, '0'));
    const length = rangesOf(group).findLast(([first]) => first <= number)?.[1] ?? 0;
    if (length === 0) return null;

    return [prefix, group, rest.slice(0, length), rest.slice(length), check].filter(Boolean);
}
