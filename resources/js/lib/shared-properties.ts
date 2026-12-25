import type { FieldChoices } from '@/lib/entity-fields';
import { type Areas, fitsArea } from '@/lib/item-layout';
import { entriesOf, fitsHeader, keepFields } from '@/lib/item-header';
import { isFilterable, isSortable } from '@/lib/property-filters';
import { fitsSortTitle } from '@/lib/sort-title';
import { keptRules, propertiesOf } from '@/lib/type-rules';
import type { EntityField, Property, PropertyDraft, SharedProperty, SortTitle, TypeHeader, TypeRule } from '@/types';

/** The common part of a shared property: the only place that lists what every type that uses it has the same. */
export type SharedPart = Omit<SharedProperty, 'id'>;

/** What of a property is common to every type once it's shared, as the server takes it. */
export function sharedPartOf(property: SharedPart): SharedPart {
    return {
        label: property.label,
        slug: property.slug,
        kind: property.kind,
        entity_type_id: property.entity_type_id ?? null,
        multiple: property.multiple ?? false,
        linked_item_types: property.linked_item_types ?? null,
        two_way: property.two_way ?? false,
        other_label: property.other_label ?? null,
        link_value: property.link_value ?? null,
        rules: property.rules ?? null,
        filterable: isFilterable(property),
        default_filter: property.default_filter ?? 'exactly',
        sortable: isSortable(property),
    };
}

/** The properties of a form with the common part of those that are shared as it is now. */
export function withShared(drafts: PropertyDraft[], properties: SharedProperty[] = []): PropertyDraft[] {
    const byId = new Map(properties.map((shared) => [shared.id, shared]));

    return drafts.map((draft) => {
        const shared = byId.get(draft.shared_property_id ?? '');

        return shared ? { ...draft, ...sharedPartOf(shared) } : draft;
    });
}

/** The shared properties that a type doesn't use yet. */
export function addableShared(properties: SharedProperty[], drafts: PropertyDraft[]): SharedProperty[] {
    const used = new Set(drafts.map((draft) => draft.shared_property_id));

    return properties.filter(({ id }) => !used.has(id));
}

/**
 * A shared property as a new property of a type. One that the type has saved, and that the form took out, comes back as
 * it was, or its header and its layout would lose it.
 */
export function draftOfShared(shared: SharedProperty, saved: Property[] = []): PropertyDraft {
    const before = saved.find((property) => property.shared_property_id === shared.id);

    return {
        ...sharedPartOf(shared),
        id: before?.id,
        key: before?.id ?? crypto.randomUUID(),
        required: before?.required ?? false,
        shared_property_id: shared.id,
    };
}

type UsingType = {
    properties: Property[];
    header: TypeHeader;
    sort_title: SortTitle;
    layout: { areas: Areas; fields: Record<string, EntityField[]> } | null;
};

/** The property of each type that uses a shared one; none for a property that isn't shared yet. */
export function propertiesUsing(
    itemTypes: Pick<UsingType, 'properties'>[],
    shared: string | null | undefined,
): Property[] {
    return itemTypes
        .flatMap(({ properties }) => properties)
        .filter(({ shared_property_id }) => !!shared && shared_property_id === shared);
}

/** The types that use a shared property, in their order. */
export function typesUsing<T extends Pick<UsingType, 'properties'>>(itemTypes: T[], shared: string): T[] {
    return itemTypes.filter(({ properties }) =>
        properties.some(({ shared_property_id }) => shared_property_id === shared),
    );
}

/**
 * The types that use a shared property whose header, sort title or card would lose what it has of it, once it has
 * another kind, or links to other entities or to several: `forget_properties_gone` in `src/models/item_type.rs` takes
 * it out.
 */
export function typesLosingDisplay<T extends UsingType>(
    itemTypes: T[],
    shared: string,
    changed: SharedPart,
    choices: FieldChoices,
): T[] {
    return typesUsing(itemTypes, shared).filter(({ properties, header, sort_title, layout }) => {
        const own = properties.find(({ shared_property_id }) => shared_property_id === shared);
        if (!own) return false;

        const entries = header.templates.flatMap(entriesOf).filter(({ property }) => property === own.id);
        const shown = [...entries.map(({ fields }) => fields), layout?.fields[own.id] ?? []];

        return (
            (entries.length > 0 && !fitsHeader(changed)) ||
            (sort_title?.flat().includes(own.id) && !fitsSortTitle(changed)) ||
            Object.entries(layout?.areas ?? {}).some(
                ([area, keys]) => keys.includes(own.id) && !fitsArea(area, changed.kind),
            ) ||
            shown.some((fields) => keepFields(fields, changed, choices).length < fields.length)
        );
    });
}

/** The types that use a shared property in rules that it no longer fits once it's `changed`. */
export function typesLosingRules<T extends Pick<UsingType, 'properties'> & { validation: TypeRule[] | null }>(
    itemTypes: T[],
    shared: string,
    changed: SharedPart,
): T[] {
    return typesUsing(itemTypes, shared).filter(({ properties, validation }) => {
        const after = properties.map(({ id, kind, shared_property_id }) => ({
            key: id,
            kind: shared_property_id === shared ? changed.kind : kind,
        }));
        const rules = validation ?? [];
        const kept = keptRules(rules, after);

        return (
            rules.length > kept.length ||
            rules.some((rule, index) => propertiesOf(rule).length > propertiesOf(kept[index]).length)
        );
    });
}
