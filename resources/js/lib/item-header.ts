import type { Translate } from '@/lib/i18n';
import type { FieldChoices } from '@/lib/entity-fields';
import { isShownGallery, type ShownGallery } from '@/lib/galleries';
import { addressText, isWebAddress } from '@/lib/web-address';
import { capitalize, lowercaseName } from '@/lib/text';
import type { EntityField, HeaderEntry, HeaderTemplate, PropertyKind, PropertyRules, WebAddress } from '@/types';

/**
 * How an item or an entity presents itself, from the header of its type: the rules shared by the header editor's
 * preview and the pages. `Header::title` in `src/models/header.rs` renders the same title; both run the cases of
 * `tests/fixtures/header-titles.json`. Properties are referenced by a key that the caller chooses (an id, a slug, or a
 * row's key in a form).
 */

/** The server's caps: templates in a header, characters in a prefix or a suffix. */
export const maxTemplates = 100;
export const maxAffix = 20;

export type HeaderProperty = {
    key: string;
    label: string;
    kind: PropertyKind;
    required: boolean;
    rules?: PropertyRules | null;
    entity_type_id?: string | null;
    multiple?: boolean;
    /** Whether it links to entities of the type it belongs to: see `withOwnType`. */
    links_to_own_type?: boolean;
};

export type Zone = 'title' | 'subtitle';

/**
 * Values by property key. Only `null`, `undefined` and a text of nothing but spaces are empty: `0` and `false` are
 * values, as on the server (`is_empty` in `src/models/values.rs`). Texts are in the format of their property, dates in
 * words, and the entities of an item apart: see `TitleValues` and `CardValues`. No title has a web address.
 */
export type Values = Record<string, string | number | boolean | WebAddress | null | undefined>;

/** An entity as a title shows it: its name, or its values by property id. An example has no `id`. */
export type ShownEntity = { id?: string; name: string; values: Values };

/** An entity, with the key of the property that links to it or, with `isValue`, that associates it with another one. */
export type EntityRef = { id: string; property: string; isValue?: boolean };

/** The same values for a title and a subtitle, with the entities of each property: see `withTitles`. */
export type TitleValues = Record<string, Values[string] | ShownEntity[]>;

/**
 * The same values for the rest of a card, with the entities of each property and the images of the galleries ready to
 * show: see `withDetails`.
 */
export type CardValues = Record<string, Values[string] | Segment[] | ShownGallery>;

/**
 * A piece of a title, a subtitle or the entities of a card; a secondary one shows smaller and paler (`HeaderText`).
 * `entity` is there for the one that names an entity, which a page can make a link, and `item` for the title of a
 * linked item, by its id, which leads to its page.
 */
export type Segment = { text: string; secondary: boolean; entity?: EntityRef; item?: string };

export type Rendered = { template: number; title: Segment[]; subtitle: Segment[] };

/**
 * Whether a property can be in a title or a subtitle: by its kind, and unless it links to entities of its own type,
 * whose titles would need each other.
 */
export function fitsHeader({ kind, links_to_own_type }: Pick<HeaderProperty, 'kind' | 'links_to_own_type'>): boolean {
    return kind === 'text' || kind === 'number' || kind === 'date' || (kind === 'entity' && !links_to_own_type);
}

/** The properties of the entity type `ownType`, those that link to it marked so; an item type has none. */
export function withOwnType<T extends Pick<HeaderProperty, 'kind' | 'entity_type_id'>>(
    properties: T[],
    ownType: string | undefined,
): (T & { links_to_own_type: boolean })[] {
    return properties.map((property) => ({
        ...property,
        links_to_own_type: property.kind === 'entity' && !!ownType && property.entity_type_id === ownType,
    }));
}

/** A property just added to a zone: no affixes, and the normal display. */
export function newEntry(property: string): HeaderEntry {
    return { ...newField(property), fields: [] };
}

/** A field just added to what is shown of an entity, the same. */
export function newField(property: string): EntityField {
    return { property, prefix: '', suffix: '', secondary: false };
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

    return properties.filter((property) => fitsHeader(property) && !used.has(property.key));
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

/** The segments as plain text, for every place that can't format them. */
export function plainText(segments: Segment[]): string {
    return segments.map(({ text }) => text).join('');
}

/** Entries already rendered (prefix, value, suffix), joined by a single space, with nothing at the ends. */
export function joinEntries(entries: Segment[][]): Segment[] {
    return entries.reduce((joined, segments, index) => {
        const spaced = index > 0 && needsSpace(plainText(joined), plainText(segments));

        return [...joined, ...(spaced ? [{ text: ' ', secondary: false }] : []), ...segments];
    }, []);
}

/** Whether the property has a value: see `Values`. */
export function hasValue(values: TitleValues | CardValues, key: string): boolean {
    const value = values[key];
    if (isShownGallery(value)) return value.images.length > 0;

    return Array.isArray(value) ? value.length > 0 : textOf(value) !== null;
}

function textOf(value: Values[string]): string | null {
    if (value === null || value === undefined || (typeof value === 'string' && value.trim() === '')) return null;
    if (isWebAddress(value)) return addressText(value);

    return String(value);
}

/** Neighbors that look the same made one, without the empty ones. */
function merged(segments: Segment[]): Segment[] {
    return segments.reduce<Segment[]>((kept, segment) => {
        const last = kept.at(-1);
        if (segment.text === '') return kept;
        if (last?.secondary !== segment.secondary || last.entity !== segment.entity || last.item !== segment.item) {
            return [...kept, segment];
        }

        return [...kept.slice(0, -1), { ...last, text: last.text + segment.text }];
    }, []);
}

/**
 * The segments of an entity, a single one of which names it: the first that isn't secondary, or else the first, without
 * the spaces around it.
 */
function named(segments: Segment[], entity: EntityRef): Segment[] {
    const shown = merged(segments);
    const naming = Math.max(
        shown.findIndex(({ text, secondary }) => !secondary && text.trim() !== ''),
        0,
    );

    return shown.flatMap((segment, index) => {
        if (index !== naming) return [segment];
        const text = segment.text.trim();
        const start = segment.text.indexOf(text);

        return [
            { ...segment, text: segment.text.slice(0, start) },
            { ...segment, text, entity },
            { ...segment, text: segment.text.slice(start + text.length) },
        ].filter(({ text }) => text !== '');
    });
}

/** The fields of an entity of `property` that have a value, or its name when none has. */
export function renderEntity(
    { id, name, values }: ShownEntity,
    { property, fields, secondary }: Pick<HeaderEntry, 'property' | 'fields' | 'secondary'>,
): Segment[] {
    const filled = fields.filter((field) => hasValue(values, field.property));
    const shown =
        filled.length === 0
            ? [{ text: name, secondary }]
            : joinEntries(
                  filled.map((field) => [
                      {
                          text: field.prefix + textOf(values[field.property]) + field.suffix,
                          secondary: field.secondary,
                      },
                  ]),
              );

    return id === undefined ? shown : named(shown, { id, property });
}

/** Entities already rendered, separated by commas, which are `secondary` or not. */
export function joinEntities(entities: Segment[][], secondary: boolean): Segment[] {
    return merged(entities.flatMap((segments, index) => [{ text: index > 0 ? ', ' : '', secondary }, ...segments]));
}

function renderEntry(entry: HeaderEntry, values: TitleValues): Segment[] {
    const { property, prefix, suffix, secondary } = entry;
    const value = values[property];
    const shown = Array.isArray(value)
        ? joinEntities(
              value.map((entity) => renderEntity(entity, entry)),
              secondary,
          )
        : [{ text: textOf(value) ?? '', secondary }];

    return merged([{ text: prefix, secondary }, ...shown, { text: suffix, secondary }]);
}

export function renderZone(entries: HeaderEntry[], values: TitleValues): Segment[] {
    return joinEntries(entries.map((entry) => renderEntry(entry, values)));
}

/** A template is usable when it has a title and every property in it has a value. */
export function isUsable(template: HeaderTemplate, values: TitleValues): boolean {
    return template.title.length > 0 && entriesOf(template).every((entry) => hasValue(values, entry.property));
}

/** “Untitled book”: what an item or an entity shows when no template is usable. */
export function untitled(singular: string, t: Translate): string {
    return capitalize(t('header.untitled', { singular: lowercaseName(singular.trim()) }));
}

/** The first usable template, rendered, or null when none is usable. */
export function renderHeader(templates: HeaderTemplate[], values: TitleValues): Rendered | null {
    const index = templates.findIndex((template) => isUsable(template, values));
    if (index === -1) return null;

    return {
        template: index,
        title: renderZone(templates[index].title, values),
        subtitle: renderZone(templates[index].subtitle, values),
    };
}

function sameFields(a: EntityField[], b: EntityField[]): boolean {
    return (
        a.length === b.length &&
        a.every(
            (field, index) =>
                field.property === b[index].property &&
                field.prefix === b[index].prefix &&
                field.suffix === b[index].suffix &&
                field.secondary === b[index].secondary,
        )
    );
}

function sameEntries(a: HeaderEntry[], b: HeaderEntry[]): boolean {
    return sameFields(a, b) && a.every((entry, index) => sameFields(entry.fields, b[index].fields));
}

/** Same title and subtitle entries, in order, affixes, display and fields included. */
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

/**
 * The property a new header uses as its title: the first required text, else the first text, else the first number,
 * else the first entity, else the first date.
 */
export function defaultTitleProperty(properties: HeaderProperty[]): HeaderProperty | undefined {
    return (
        properties.find((property) => property.kind === 'text' && property.required) ??
        properties.find((property) => property.kind === 'text') ??
        properties.find((property) => property.kind === 'number') ??
        properties.find((property) => property.kind === 'entity' && fitsHeader(property)) ??
        properties.find((property) => property.kind === 'date')
    );
}

/** One template titled by the default title property, followed by its fallbacks; none if nothing can be a title. */
export function defaultTemplates(properties: HeaderProperty[]): HeaderTemplate[] {
    const property = defaultTitleProperty(properties);
    if (!property) return [];

    const template = { title: [newEntry(property.key)], subtitle: [] };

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

/** The properties the templates use that are gone from `properties`, or that no longer fit a header. */
export function propertiesLeavingHeader(
    templates: HeaderTemplate[],
    properties: Pick<HeaderProperty, 'key' | 'kind' | 'links_to_own_type'>[],
): Set<string> {
    const fitting = new Set(properties.filter(fitsHeader).map(({ key }) => key));

    return new Set(usedProperties(templates).filter((key) => !fitting.has(key)));
}

/**
 * The `fields` of a property without those that `choices` don't have for its entity type, as `FieldChoices::keep` does.
 */
export function keepFields(
    fields: EntityField[],
    property: Parameters<FieldChoices>[0] | undefined,
    choices: FieldChoices,
): EntityField[] {
    const allowed = new Set(property ? choices(property).map(({ id }) => id) : []);

    return fields.filter((field) => allowed.has(field.property));
}

/** The templates without the fields that their property no longer offers. */
export function withoutGoneFields<T extends HeaderTemplate>(
    templates: T[],
    properties: HeaderProperty[],
    choices: FieldChoices,
): T[] {
    const byKey = new Map(properties.map((property) => [property.key, property]));
    const keep = (entries: HeaderEntry[]) =>
        entries.map((entry) => ({
            ...entry,
            fields: keepFields(entry.fields, byKey.get(entry.property), choices),
        }));

    return templates.map((template) => ({
        ...template,
        title: keep(template.title),
        subtitle: keep(template.subtitle),
    }));
}

/**
 * The templates once the properties have changed: entries whose property is gone or no longer fits a header are
 * dropped, and fields that their property no longer offers, then templates left without a title; if anything was
 * dropped, copies too, as the server does when a property goes. If no template is left, the default ones.
 */
export function pruneTemplates<T extends HeaderTemplate>(
    templates: T[],
    properties: HeaderProperty[],
    wrap: (template: HeaderTemplate) => T,
    choices: FieldChoices,
): T[] {
    const gone = propertiesLeavingHeader(templates, properties);
    const removed = (key: string) => gone.has(key);
    const fitting = withoutGoneFields(templates, properties, choices);
    const changed = gone.size > 0 || !templates.every((template, index) => sameTemplate(template, fitting[index]));
    const kept = fitting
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
