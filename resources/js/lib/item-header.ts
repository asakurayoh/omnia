import type { Translate } from '@/lib/i18n';
import { capitalize, lowercaseName } from '@/lib/text';
import type { HeaderEntry, HeaderTemplate, PropertyKind } from '@/types';

/**
 * How an item presents itself, from the header of its type: the rules shared by the header editor's preview and the
 * item pages. Properties are referenced by a key that the caller chooses (an id, a slug, or a row's key in a form).
 */

/** The server's caps: templates in a header, characters in a prefix or a suffix. */
export const maxTemplates = 100;
export const maxAffix = 20;

export type HeaderProperty = { key: string; label: string; kind: PropertyKind; required: boolean };

export type Zone = 'title' | 'subtitle';

/**
 * Values by property key. Only `null`, `undefined` and a text of nothing but spaces are empty: `0` and `false` are
 * values, as on the server (`is_empty` in `src/models/item.rs`).
 */
export type Values = Record<string, string | number | boolean | null | undefined>;

export type Rendered = { template: number; title: string; subtitle: string };

/** Whether a property of this kind can be in a title or a subtitle. */
export function fitsHeader(kind: PropertyKind): boolean {
    return kind === 'text' || kind === 'number';
}

export function entriesOf(template: HeaderTemplate): HeaderEntry[] {
    return [...template.title, ...template.subtitle];
}

/** The properties the templates use, each once. */
export function usedProperties(templates: HeaderTemplate[]): string[] {
    return [...new Set(templates.flatMap((template) => entriesOf(template).map(({ property }) => property)))];
}

/** What the Add a property menu lists: the properties that fit a header and that the template doesn't use yet. */
export function addableProperties(template: HeaderTemplate, properties: HeaderProperty[]): HeaderProperty[] {
    const used = new Set(usedProperties([template]));

    return properties.filter(({ key, kind }) => fitsHeader(kind) && !used.has(key));
}

/** The zone a dragged property has moved into since `before`, when it left the other one; none otherwise. */
export function zoneEntered(before: HeaderTemplate, now: HeaderTemplate, property: string): Zone | undefined {
    const holds = (template: HeaderTemplate, zone: Zone) => template[zone].some((entry) => entry.property === property);

    return (['title', 'subtitle'] as const).find((zone) => holds(now, zone) && !holds(before, zone));
}

/** Two entries get a space between them, unless the joint already has one. */
export function needsSpace(before: string, after: string): boolean {
    return !/\s$/.test(before) && !/^\s/.test(after);
}

/** Entries already rendered (prefix, value, suffix), joined by a single space, with nothing at the ends. */
export function joinEntries(parts: string[]): string {
    return parts.reduce(
        (text, part, index) => (index > 0 && needsSpace(text, part) ? `${text} ${part}` : text + part),
        '',
    );
}

function valueOf(values: Values, key: string): string | null {
    const value = values[key];
    if (value === null || value === undefined || (typeof value === 'string' && value.trim() === '')) return null;

    return String(value);
}

export function renderZone(entries: HeaderEntry[], values: Values): string {
    return joinEntries(entries.map((entry) => entry.prefix + (valueOf(values, entry.property) ?? '') + entry.suffix));
}

/** A template is usable when it has a title and every property in it has a value. */
export function isUsable(template: HeaderTemplate, values: Values): boolean {
    return template.title.length > 0 && entriesOf(template).every((entry) => valueOf(values, entry.property) !== null);
}

/** “Untitled book”: what an item shows when no template is usable. */
export function untitled(singular: string, t: Translate): string {
    return capitalize(t('header.untitled', { singular: lowercaseName(singular.trim()) }));
}

/** The first usable template, rendered, or null when the item is untitled. */
export function renderHeader(templates: HeaderTemplate[], values: Values): Rendered | null {
    const index = templates.findIndex((template) => isUsable(template, values));
    if (index === -1) return null;

    return {
        template: index,
        title: renderZone(templates[index].title, values),
        subtitle: renderZone(templates[index].subtitle, values),
    };
}

/**
 * The properties an item shows under its header: those with a value that the rendered template doesn't use, in the
 * order of `keys`. With no usable template, every property with a value.
 */
export function otherProperties(
    keys: string[],
    templates: HeaderTemplate[],
    values: Values,
    rendered: Rendered | null = renderHeader(templates, values),
): string[] {
    const used = new Set(rendered ? entriesOf(templates[rendered.template]).map(({ property }) => property) : []);

    return keys.filter((key) => !used.has(key) && valueOf(values, key) !== null);
}

function sameEntries(a: HeaderEntry[], b: HeaderEntry[]): boolean {
    return (
        a.length === b.length &&
        a.every(
            (entry, index) =>
                entry.property === b[index].property &&
                entry.prefix === b[index].prefix &&
                entry.suffix === b[index].suffix,
        )
    );
}

/** Same title and subtitle entries, in order, affixes included. */
export function sameTemplate(a: HeaderTemplate, b: HeaderTemplate): boolean {
    return sameEntries(a.title, b.title) && sameEntries(a.subtitle, b.subtitle);
}

function isRequired(key: string, properties: HeaderProperty[]): boolean {
    return properties.some((property) => property.key === key && property.required);
}

/** The entries that may be empty, which a fallback can do without. */
export function optionalEntries(template: HeaderTemplate, properties: HeaderProperty[]): HeaderEntry[] {
    return entriesOf(template).filter((entry) => !isRequired(entry.property, properties));
}

/** The combinations of `size` positions among `count`, keeping the earliest positions first. */
function* combinations(count: number, size: number, start = 0): Generator<number[]> {
    if (size === 0) {
        yield [];
        return;
    }
    for (let first = start; first <= count - size; first++) {
        for (const rest of combinations(count, size - 1, first + 1)) yield [first, ...rest];
    }
}

/**
 * The variants of a template without some of its optional properties, from the most complete to the simplest; at the
 * same size, the variant that keeps the earlier properties comes first. Variants with an empty title, and copies of
 * the template or of `existing` ones, are skipped; at most `limit` are returned.
 */
export function generateFallbacks(
    template: HeaderTemplate,
    properties: HeaderProperty[],
    existing: HeaderTemplate[] = [],
    limit = Infinity,
): HeaderTemplate[] {
    const optional = optionalEntries(template, properties);
    const found: HeaderTemplate[] = [];

    for (let kept = optional.length - 1; kept >= 0; kept--) {
        for (const positions of combinations(optional.length, kept)) {
            if (found.length >= limit) return found;

            const keeps = (entry: HeaderEntry) =>
                !optional.includes(entry) || positions.some((position) => optional[position] === entry);
            const variant = {
                title: template.title.filter(keeps).map((entry) => ({ ...entry })),
                subtitle: template.subtitle.filter(keeps).map((entry) => ({ ...entry })),
            };

            if (
                variant.title.length > 0 &&
                ![template, ...existing, ...found].some((other) => sameTemplate(variant, other))
            ) {
                found.push(variant);
            }
        }
    }

    return found;
}

/** Inserts the fallbacks of the template at `index` right after it, up to `maxTemplates` in all. */
export function insertFallbacks<T extends HeaderTemplate>(
    templates: T[],
    index: number,
    properties: HeaderProperty[],
    wrap: (template: HeaderTemplate) => T,
): T[] {
    const fallbacks = generateFallbacks(
        templates[index],
        properties,
        templates,
        Math.max(0, maxTemplates - templates.length),
    );

    return [...templates.slice(0, index + 1), ...fallbacks.map(wrap), ...templates.slice(index + 1)];
}

/** The property a new header uses as its title: the first required text, else the first text, else the first number. */
export function defaultTitleProperty(properties: HeaderProperty[]): HeaderProperty | undefined {
    return (
        properties.find((property) => property.kind === 'text' && property.required) ??
        properties.find((property) => property.kind === 'text') ??
        properties.find((property) => property.kind === 'number')
    );
}

/** One template titled by the default title property, followed by its fallbacks; none if nothing can be a title. */
export function defaultTemplates(properties: HeaderProperty[]): HeaderTemplate[] {
    const property = defaultTitleProperty(properties);
    if (!property) return [];

    const template = { title: [{ property: property.key, prefix: '', suffix: '' }], subtitle: [] };

    return [template, ...generateFallbacks(template, properties)];
}

/** The templates (indices) identical to an earlier one. */
export function copyIndices(templates: HeaderTemplate[]): number[] {
    return templates.flatMap((template, index) =>
        templates.slice(0, index).some((other) => sameTemplate(template, other)) ? [index] : [],
    );
}

/** Keeps the first of identical templates. */
export function mergeIdentical<T extends HeaderTemplate>(templates: T[]): T[] {
    const copies = new Set(copyIndices(templates));

    return templates.filter((_, index) => !copies.has(index));
}

function withoutEntries<T extends HeaderTemplate>(template: T, removed: (key: string) => boolean): T {
    return {
        ...template,
        title: template.title.filter((entry) => !removed(entry.property)),
        subtitle: template.subtitle.filter((entry) => !removed(entry.property)),
    };
}

/** The properties the templates use that are gone from `properties`, or of a kind that no longer fits a header. */
export function propertiesLeavingHeader(
    templates: HeaderTemplate[],
    properties: Pick<HeaderProperty, 'key' | 'kind'>[],
): Set<string> {
    const fitting = new Set(properties.filter(({ kind }) => fitsHeader(kind)).map(({ key }) => key));

    return new Set(usedProperties(templates).filter((key) => !fitting.has(key)));
}

/**
 * The templates once the properties have changed: entries whose property is gone or no longer fits a header are
 * dropped, then templates left without a title; if anything was dropped, copies too, as the server does when a
 * property goes. If no template is left, the default ones.
 */
export function pruneTemplates<T extends HeaderTemplate>(
    templates: T[],
    properties: HeaderProperty[],
    wrap: (template: HeaderTemplate) => T,
): T[] {
    const gone = propertiesLeavingHeader(templates, properties);
    const removed = (key: string) => gone.has(key);
    const changed = gone.size > 0;
    const kept = templates
        .map((template) => withoutEntries(template, removed))
        .filter((template) => template.title.length > 0);
    const pruned = changed ? mergeIdentical(kept) : kept;

    return pruned.length > 0 ? pruned : defaultTemplates(properties).map(wrap);
}

/** The templates (indices) whose whole title is made of the given properties, which removing them would empty. */
export function templatesTitledOnlyBy(templates: HeaderTemplate[], keys: Set<string>): number[] {
    return templates.flatMap((template, index) =>
        template.title.length > 0 && template.title.every((entry) => keys.has(entry.property)) ? [index] : [],
    );
}

/** The templates (indices) where a property appears. */
export function templatesUsing(templates: HeaderTemplate[], key: string): number[] {
    return templates.flatMap((template, index) =>
        entriesOf(template).some((entry) => entry.property === key) ? [index] : [],
    );
}

/** The templates (indices) that become copies of an earlier one once the given properties are removed. */
export function templatesMergedWithout(templates: HeaderTemplate[], keys: Set<string>): number[] {
    return copyIndices(templates.map((template) => withoutEntries(template, (key) => keys.has(key))));
}

const samples: Partial<Record<PropertyKind, string[]>> = {
    text: ['Dune', 'Frank Herbert', 'Ace Books', 'Arrakis', 'Paul Atreides', 'Chani'],
    number: ['1965', '3', '412', '12', '7', '24'],
};

/** Fixed example values for the preview: the nth property of a kind gets the nth example of that kind. */
export function sampleValues(properties: HeaderProperty[]): Record<string, string> {
    const counts: Partial<Record<PropertyKind, number>> = {};
    const values: Record<string, string> = {};

    for (const property of properties) {
        const examples = samples[property.kind];
        if (!examples) continue;

        const position = counts[property.kind] ?? 0;
        counts[property.kind] = position + 1;
        values[property.key] = examples[position % examples.length];
    }

    return values;
}
