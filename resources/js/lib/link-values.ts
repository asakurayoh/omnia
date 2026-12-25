import type { LinkValue, Property, PropertyDraft } from '@/types';

/** A property whose change deletes the values that `count` items or entities associate with those it links to. */
export type LostValues = { property: Property & { link_value: LinkValue }; count: number };

/**
 * What saving `drafts` would delete: the values of each saved property that no longer associates one, or one of another
 * kind or entity type, as `LinkValue::keeps_values` decides on the server. `counts` gives, by property id, how many
 * items or entities have such values.
 */
export function lostValues(saved: Property[], drafts: PropertyDraft[], counts: Record<string, number>): LostValues[] {
    return saved.flatMap((property) => {
        const { link_value: before } = property;
        const draft = drafts.find(({ id }) => id === property.id);
        const count = counts[property.id] ?? 0;
        if (!before || !draft || count === 0) return [];

        const after = draft.link_value;
        const kept = after?.kind === before.kind && after.entity_type_id === before.entity_type_id;

        return kept ? [] : [{ property: { ...property, link_value: before }, count }];
    });
}

/**
 * How many of something the server refused to delete, by property id: its errors under `link_values`, for the items or
 * entities whose values would go, or under `images`, for the images of a gallery.
 */
export function refusedCounts(
    errors: Record<string, string | undefined>,
    field: 'link_values' | 'images' = 'link_values',
): Record<string, number> {
    const prefix = `${field}.`;

    return Object.fromEntries(
        Object.entries(errors)
            .filter(([path]) => path.startsWith(prefix))
            .map(([path, count]) => [path.slice(prefix.length), Number(count)]),
    );
}
