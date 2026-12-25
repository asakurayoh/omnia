import type { ShownImage } from '@/lib/images';
import type { SavedImage } from '@/types';

/** A gallery as a card shows it, in its order. */
export type ShownGallery = { images: ShownImage[] };

/** Whether the value of a property is a gallery with images, as the server sends it, rather than entities. */
export function isGallery(value: unknown): value is SavedImage[] {
    if (!Array.isArray(value) || value.length === 0) return false;
    const first: unknown = value[0];

    return typeof first === 'object' && first !== null && 'width' in first;
}

export function isShownGallery(value: unknown): value is ShownGallery {
    return typeof value === 'object' && value !== null && 'images' in value;
}

/** The most thumbnails of the row of a card, before the tile that counts the others. */
const mostInRow = 4;

/** The narrowest thumbnail, in pixels, as `min-w-6`. */
const narrowest = 24;

/**
 * How many images the single row of a card shows, from the first: all of them when they fit, or else as many as leave
 * room for the tile that counts the others, which is as wide as it's high. Their widths follow their proportions, in
 * `ratios`. There is always one, which shrinks if it must.
 */
export function shownInRow(ratios: number[], row: { width: number; height: number; gap: number }): number {
    const widthOf = (count: number) =>
        ratios
            .slice(0, count)
            .reduce((total, ratio) => total + Math.max(ratio * row.height, narrowest) + row.gap, -row.gap);
    if (ratios.length <= mostInRow && widthOf(ratios.length) <= row.width) return ratios.length;

    let count = Math.min(mostInRow, ratios.length - 1);
    while (count > 1 && widthOf(count) + row.gap + row.height > row.width) count--;

    return Math.max(count, 1);
}
