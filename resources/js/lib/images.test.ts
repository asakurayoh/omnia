import { describe, expect, it, vi } from 'vite-plus/test';

import { imageAttributes, imageSize, refusalOf, savedImage } from '@/lib/images';

const file = (start: number[] | string, size = 100) => {
    const bytes = new Uint8Array(size);
    bytes.set(typeof start === 'string' ? new TextEncoder().encode(start) : start);

    return new Blob([bytes]);
};
const jpeg = [0xff, 0xd8, 0xff, 0xe0];
const limit = 10 * 1024 * 1024;

describe('refusalOf', () => {
    it('accepts a JPEG, a PNG, a WebP and an AVIF up to 10 MB', async () => {
        expect(await refusalOf(file(jpeg))).toBeNull();
        expect(await refusalOf(file([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]))).toBeNull();
        expect(await refusalOf(file('RIFF....WEBP'))).toBeNull();
        expect(await refusalOf(file('\0\0\0 ftypavif'))).toBeNull();
        expect(await refusalOf(file(jpeg, limit))).toBeNull();
    });

    it('refuses the other types by their content, then what is too heavy', async () => {
        expect(await refusalOf(file('GIF89a'))).toBe('errors.image_type');
        expect(await refusalOf(file('RIFF....WAVE'))).toBe('errors.image_type');
        // An animated AVIF, then a phone's HEIC photo.
        expect(await refusalOf(file('\0\0\0 ftypavis'))).toBe('errors.image_type');
        expect(await refusalOf(file('\0\0\0 ftypheic'))).toBe('errors.image_type');
        expect(await refusalOf(new Blob([]))).toBe('errors.image_type');
        expect(await refusalOf(file('text', limit + 1))).toBe('errors.image_type');
        expect(await refusalOf(file(jpeg, limit + 1))).toBe('errors.image_size');
    });

    it('refuses a file that is gone since it was chosen', async () => {
        const gone = file(jpeg);
        vi.spyOn(gone, 'slice').mockReturnValue(gone);
        vi.spyOn(gone, 'arrayBuffer').mockRejectedValue(new DOMException('Gone.', 'NotFoundError'));

        expect(await refusalOf(gone)).toBe('errors.image_unreadable');
    });
});

describe('savedImage', () => {
    it('offers the reduced widths', () => {
        expect(savedImage('/items/1', { id: 'a', width: 800, height: 1200 })).toMatchObject({
            src: '/items/1/images/a/384?v=1',
            srcSet: '/items/1/images/a/128?v=1 128w, /items/1/images/a/256?v=1 256w, /items/1/images/a/384?v=1 384w',
            width: 800,
            height: 1200,
        });
    });

    it('gives a narrow image its real width, once', () => {
        const { src, srcSet } = savedImage('/items/1', { id: 'a', width: 200, height: 100 });

        expect(src).toBe('/items/1/images/a/256?v=1');
        expect(srcSet).toBe('/items/1/images/a/128?v=1 128w, /items/1/images/a/256?v=1 200w');
        expect(savedImage('/items/1', { id: 'a', width: 60, height: 60 }).srcSet).toBe('/items/1/images/a/128?v=1 60w');
    });
});

describe('the larger image', () => {
    it('has an address of its own, out of what a page loads', () => {
        const image = savedImage('/items/1', { id: 'a', width: 385, height: 100 });

        expect(image.larger).toBe('/items/1/images/a/1280?v=1');
        expect(JSON.stringify(imageAttributes(image))).not.toContain('1280');
    });

    it('is the widest reduced one when the original is no wider', () => {
        expect(savedImage('/items/1', { id: 'a', width: 384, height: 100 }).larger).toBeUndefined();
    });
});

describe('imageSize', () => {
    it('keeps the proportions within 12rem of height', () => {
        expect(imageSize({ src: '', width: 100, height: 400 })).toEqual({
            width: 'min(100%, 3rem)',
            aspectRatio: '100 / 400',
        });
    });
});
