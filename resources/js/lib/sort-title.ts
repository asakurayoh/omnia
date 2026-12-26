import { entriesOf, type HeaderProperty } from '@/lib/item-header';
import { slugsByKey } from '@/lib/slug';
import type { HeaderTemplate } from '@/types';

/**
 * What the lists of a type are sorted by in the order of titles, when an administrator chose it: lines of properties,
 * referenced by a key that the caller chooses. The server stores them by id, and receives them by slug.
 */

/** A line in a form: `key` tells it apart while it moves. */
export type SortLine = { key: string; properties: string[] };

/** The server's cap. */
export const maxLines = 100;

export function newLine(properties: string[] = []): SortLine {
    return { key: crypto.randomUUID(), properties };
}

/** Whether a property can be in a sort title, as `TypeProperty::fits_sort_title` in `src/models/property.rs`. */
export function fitsSortTitle({
    kind,
    multiple,
    links_to_own_type,
}: Pick<HeaderProperty, 'kind' | 'multiple' | 'links_to_own_type'>): boolean {
    switch (kind) {
        case 'text':
        case 'number':
        case 'boolean':
        case 'date':
            return true;
        case 'entity':
            return !multiple && !links_to_own_type;
        case 'long_text':
        case 'url':
        case 'gallery':
        case 'item':
            return false;
    }
}

/**
 * What **Custom** starts with: the properties of the title, then of the subtitle, of the first template, each on its
 * own line, or an empty line when none can be there.
 */
export function defaultLines(templates: HeaderTemplate[], properties: HeaderProperty[]): string[][] {
    const fitting = new Set(properties.filter(fitsSortTitle).map(({ key }) => key));
    const lines = templates
        .slice(0, 1)
        .flatMap(entriesOf)
        .flatMap(({ property }) => (fitting.has(property) ? [[property]] : []));

    return lines.length > 0 ? lines : [[]];
}

/** The lines with a property: saving leaves the others out. */
export function filledLines(lines: SortLine[]): SortLine[] {
    return lines.filter(({ properties }) => properties.length > 0);
}

/** The lines as the server expects them: each property by its slug. */
export function sortTitleFields(lines: SortLine[], properties: { key: string; slug: string }[]): string[][] {
    const slugs = slugsByKey(properties);

    return lines.map((line) => line.properties.map((key) => slugs.get(key) ?? key));
}

/** The line that a dragged property has moved into since `before`, when it left another one; none otherwise. */
export function lineEntered(before: SortLine[], now: SortLine[], property: string): string | undefined {
    const holding = (lines: SortLine[]) => lines.find(({ properties }) => properties.includes(property))?.key;
    const line = holding(now);

    return line === holding(before) ? undefined : line;
}

/** The properties that a line can add: those that fit and that no line has. */
export function addableToLines<T extends HeaderProperty>(lines: SortLine[], properties: T[]): T[] {
    const used = new Set(lines.flatMap((line) => line.properties));

    return properties.filter((property) => fitsSortTitle(property) && !used.has(property.key));
}

/** The properties of the saved `lines` that are gone from `properties`, or that no longer fit a sort title. */
export function propertiesLeavingSortTitle(
    lines: string[][],
    properties: Pick<HeaderProperty, 'key' | 'kind' | 'multiple' | 'links_to_own_type'>[],
): Set<string> {
    const fitting = new Set(properties.filter(fitsSortTitle).map(({ key }) => key));

    return new Set(lines.flat().filter((key) => !fitting.has(key)));
}
