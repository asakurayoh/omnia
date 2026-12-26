import type { Property, PropertyDraft } from '@/types';

/** A gallery that saving the properties deletes, with its images, those of every user. */
export type DeletedGallery = { property: Property; count: number };

/** The saved galleries that `drafts` leaves out, when they have images: `counts` gives how many, by property id. */
export function deletedGalleries(
    saved: Property[],
    drafts: Pick<PropertyDraft, 'id'>[],
    counts: Record<string, number>,
): DeletedGallery[] {
    const kept = new Set(drafts.map(({ id }) => id));

    return saved.flatMap((property) => {
        const count = counts[property.id] ?? 0;

        return property.kind === 'gallery' && !kept.has(property.id) && count > 0 ? [{ property, count }] : [];
    });
}
