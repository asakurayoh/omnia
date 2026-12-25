import { describe, expect, it } from 'vite-plus/test';

import { centeredArea, placeOf, toOriginal, toShown } from '@/lib/image-area';

describe('centeredArea', () => {
    it('is in the center, within the image', () => {
        expect(centeredArea({ width: 600, height: 900 })).toEqual({ x: 60, y: 210, size: 480 });
        expect(centeredArea({ width: 1, height: 1 })).toEqual({ x: 0, y: 0, size: 1 });
    });
});

describe('toOriginal and toShown', () => {
    const photo = { width: 4000, height: 3000 };

    it('convert between the pixels of the original and those of the file shown, 384 px wide', () => {
        expect(toShown({ x: 1000, y: 500, size: 2000 }, photo)).toEqual({ x: 96, y: 48, size: 192 });
        expect(toOriginal({ x: 96, y: 48, size: 192 }, photo)).toEqual({ x: 1000, y: 500, size: 2000 });
    });

    it('change nothing for an image shown as it is', () => {
        const area = { x: 10, y: 20, size: 100 };

        expect(toShown(area, { width: 200, height: 300 })).toEqual(area);
        expect(toOriginal(area, { width: 200, height: 300 })).toEqual(area);
    });

    it('stay within what the server accepts, however the pixels round', () => {
        for (const image of [photo, { width: 385, height: 1000 }, { width: 3001, height: 997 }]) {
            const shorter = Math.min(image.width, image.height);
            const { width } = { width: Math.min(384, image.width) };
            const height = Math.ceil((image.height * width) / image.width);
            const largest = Math.min(width, height);

            for (const size of [Math.floor(largest / 3), Math.round(largest / 2), largest]) {
                const area = toOriginal({ x: width - size, y: height - size, size }, image);

                expect(area.x + area.size).toBeLessThanOrEqual(image.width);
                expect(area.y + area.size).toBeLessThanOrEqual(image.height);
                expect(area.size * 3).toBeGreaterThanOrEqual(shorter);
            }
        }
    });
});

describe('placeOf', () => {
    it('leaves only the area in the frame, without stretching the image', () => {
        expect(placeOf({ x: 100, y: 50, size: 200 }, { width: 400, height: 600 })).toEqual({
            left: '-50%',
            top: '-25%',
            width: '200%',
            height: '300%',
        });
    });
});
