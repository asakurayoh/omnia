import { widestReduced } from '@/lib/images';
import type { ImageArea, SavedImage } from '@/types';

type Size = Pick<SavedImage, 'width' | 'height'>;

const clamp = (value: number, min: number, max: number) => Math.min(Math.max(value, min), max);

/** How many times smaller the largest area may get; the server refuses a smaller one, see `src/models/image.rs`. */
export const maxZoom = 3;

/** How many pixels of the original one of the file shown is: that file is `widestReduced` wide at most. */
const scaleOf = ({ width }: Size) => width / Math.min(width, widestReduced);

/** The area a new image starts with, in its center, a little smaller than the image so that its edges show. */
export function centeredArea({ width, height }: Size): ImageArea {
    const size = Math.ceil(Math.min(width, height) * 0.8);

    return { x: Math.floor((width - size) / 2), y: Math.floor((height - size) / 2), size };
}

/** An area of the file shown as one of the original, within the limits that the server checks. */
export function toOriginal({ x, y, size }: ImageArea, image: Size): ImageArea {
    const scale = scaleOf(image);
    const largest = Math.min(image.width, image.height);
    const original = clamp(Math.round(size * scale), Math.ceil(largest / maxZoom), largest);

    return {
        x: clamp(Math.round(x * scale), 0, image.width - original),
        y: clamp(Math.round(y * scale), 0, image.height - original),
        size: original,
    };
}

/** An area of the original as one of the file shown. */
export function toShown({ x, y, size }: ImageArea, image: Size): ImageArea {
    const scale = scaleOf(image);

    return { x: Math.round(x / scale), y: Math.round(y / scale), size: Math.round(size / scale) };
}

/** Where the whole image goes so that only `area` shows in a round frame, in percentages of that frame. */
export function placeOf({ x, y, size }: ImageArea, { width, height }: Size) {
    const share = (length: number) => `${(length / size) * 100}%`;

    return { left: share(-x), top: share(-y), width: share(width), height: share(height) };
}
