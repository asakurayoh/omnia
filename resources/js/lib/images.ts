import type { TranslationKey } from '@/lib/i18n';
import type { SavedImage } from '@/types';

/** What the server accepts; see `src/actions/images.rs`. */
export const imageTypes = 'image/jpeg,image/png,image/webp,image/avif';
const maxBytes = 10 * 1024 * 1024;
const maxPixels = 64_000_000;

/** The widths of the reduced images the server makes, but for `largest`. */
const widths = [128, 256, 384];
/** That of the image that opens over a page: apart, so that no page loads it before. */
const largest = 1280;

/** The width of the largest file of an image that a page shows: that of the original, up to this. */
export const widestReduced = widths[widths.length - 1];

/**
 * In the address of each reduced image, which browsers keep for a year. Raise it when the server makes the same widths
 * otherwise, in another format or quality, so that browsers load the new ones; see `docs/images.md`.
 */
const version = 1;

/**
 * An image as a page shows it, `width` and `height` being those of the original. `larger` is the address of a larger
 * one, when there can be one: it's loaded only once it's opened.
 */
export type ShownImage = {
    src: string;
    srcSet?: string;
    sizes?: string;
    width: number;
    height: number;
    larger?: string;
};

/** What an `<img>` takes of it. */
export function imageAttributes({ src, srcSet, sizes, width, height }: ShownImage) {
    return { src, srcSet, sizes, width, height };
}

/**
 * The reduced images of a saved image, under the address of what it belongs to. One narrower than a reduced width isn't
 * enlarged: it says its real width, once. `sizes` is how wide the page shows it, by default on a card and in a form:
 * `w-22`, then `w-32`.
 */
export function savedImage(
    path: string,
    { id, width, height }: SavedImage,
    sizes = '(min-width: 480px) 128px, 88px',
): ShownImage {
    const reduced = widths.filter((_, index) => index === 0 || widths[index - 1] < width);
    const address = (reducedWidth: number) => `${path}/images/${id}/${reducedWidth}?v=${version}`;

    return {
        src: address(reduced[reduced.length - 1]),
        srcSet: reduced.map((reducedWidth) => `${address(reducedWidth)} ${Math.min(reducedWidth, width)}w`).join(', '),
        sizes,
        width,
        height,
        larger: width > widths[widths.length - 1] ? address(largest) : undefined,
    };
}

/** An image as wide as its place, up to `maxRem` high, in its proportions: whole, and in place before it loads. */
export function imageSize({ width, height }: ShownImage, maxRem = 12) {
    return { width: `min(100%, ${(maxRem * width) / height}rem)`, aspectRatio: `${width} / ${height}` };
}

/** Whether `bytes`, the first of a file, are those of a JPEG, a PNG, a WebP or a still AVIF: its name can say anything. */
function isAcceptedType(bytes: Uint8Array): boolean {
    const text = String.fromCharCode(...bytes);

    return (
        text.startsWith('\xff\xd8\xff') ||
        text.startsWith('\x89PNG\r\n\x1a\n') ||
        (text.startsWith('RIFF') && text.slice(8, 12) === 'WEBP') ||
        text.slice(4, 12) === 'ftypavif'
    );
}

/** Why a file is refused before it's sent, with the server's own messages, or `null`. */
export async function refusalOf(file: Blob): Promise<TranslationKey | null> {
    try {
        if (!isAcceptedType(new Uint8Array(await file.slice(0, 12).arrayBuffer()))) return 'errors.image_type';
    } catch {
        // Deleted since it was chosen, for instance.
        return 'errors.image_unreadable';
    }

    return file.size > maxBytes ? 'errors.image_size' : null;
}

/** `image` drawn `maxWidth` wide at most, in its proportions, or `null` when the browser can't. */
function reduced(image: HTMLImageElement, maxWidth: number): Promise<Blob | null> {
    const canvas = document.createElement('canvas');
    canvas.width = maxWidth;
    canvas.height = Math.ceil((image.naturalHeight * maxWidth) / image.naturalWidth);
    const context = canvas.getContext('2d');
    if (!context) return Promise.resolve(null);
    context.imageSmoothingQuality = 'high';
    context.drawImage(image, 0, 0, canvas.width, canvas.height);

    return new Promise((resolve) => canvas.toBlob(resolve));
}

/**
 * The image of a file, which the caller revokes, or `null` when the browser can't read it or the server wouldn't. With
 * `maxWidth`, a wider one gives a file of that width, like the reduced images of a saved one.
 */
export async function previewOf(file: Blob, maxWidth = Infinity): Promise<ShownImage | null> {
    const src = URL.createObjectURL(file);
    const image = new Image();
    image.src = src;

    try {
        await image.decode();
        const { naturalWidth: width, naturalHeight: height } = image;
        if (width * height <= maxPixels) {
            if (width <= maxWidth) return { src, width, height };
            const smaller = await reduced(image, maxWidth);
            if (smaller) {
                URL.revokeObjectURL(src);

                return { src: URL.createObjectURL(smaller), width, height };
            }
        }
    } catch {
        // Damaged.
    }
    URL.revokeObjectURL(src);

    return null;
}
