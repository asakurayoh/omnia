import { describe, expect, it } from 'vite-plus/test';

import { isGallery, shownInRow } from '@/lib/galleries';

import { draftErrors, draftOf, valuesOf } from '@/lib/item-values';
import { withDetails, withTitles } from '@/lib/entity-links';
import { deletedGalleries } from '@/lib/deleted-galleries';
import type { Property } from '@/types';

const image = (id: string) => ({ id, width: 800, height: 600 });
const photos: Property = { id: 'photos', label: 'Photos', slug: 'photos', kind: 'gallery', required: true };

describe('isGallery', () => {
    it('tells images from entities, whichever shape they have', () => {
        expect(isGallery([image('a')])).toBe(true);
        for (const value of [
            [],
            ['frank'],
            [{ entity: 'keanu', value: 'Neo' }],
            { url: 'https://example.com' },
            null,
        ]) {
            expect(isGallery(value)).toBe(false);
        }
    });
});

describe('shownInRow', () => {
    // 50 px high, so a square is 50 px wide, and the tile too.
    const row = (width: number) => ({ width, height: 50, gap: 5 });

    it('shows them all without a tile when they fit, four at most', () => {
        expect(shownInRow([1, 1, 1, 1], row(215))).toBe(4);
        expect(shownInRow([1, 1, 1, 1, 1], row(1000))).toBe(4);
        expect(shownInRow([1], row(50))).toBe(1);
    });

    it('leaves room for the tile that counts the others', () => {
        expect(shownInRow([1, 1, 1, 1], row(214))).toBe(2);
        expect(shownInRow([1, 1, 1, 1, 1, 1], row(270))).toBe(4);
        expect(shownInRow([1, 1, 1, 1, 1, 1], row(269))).toBe(3);
    });

    it('depends on the width of each image, and always shows one', () => {
        expect(shownInRow([2, 1, 1, 1, 1], row(270))).toBe(3);
        expect(shownInRow([10, 1], row(100))).toBe(1);
        // One that would be too thin has a width of its own.
        expect(shownInRow([0.01, 0.01, 0.01], row(80))).toBe(1);
        expect(shownInRow([0.01, 0.01, 0.01], row(82))).toBe(3);
    });
});

describe('a gallery in a form', () => {
    it('holds its images, and sends their ids in their order', () => {
        const draft = draftOf([photos], { photos: [image('b'), image('a')] });

        expect(draft).toEqual({ photos: { images: [image('b'), image('a')] } });
        expect(valuesOf([photos], draft)).toEqual({ photos: ['b', 'a'] });
        expect(draftErrors([photos], draft, () => false)).toEqual({});
    });

    it('needs an image when it is required', () => {
        const draft = draftOf([photos], {});

        expect(valuesOf([photos], draft)).toEqual({ photos: null });
        expect(draftErrors([photos], draft, () => false)).toEqual({ 'values.photos': 'errors.required' });
    });
});

it('shows a gallery on a card, by the address of its item, and never in a title', () => {
    const formats = { locale: 'en', ranges: {} } as unknown as Parameters<typeof withTitles>[3];
    const entityOf = () => ({ name: '', values: {} });
    const values = { photos: [image('a')] };

    const { photos: shown } = withDetails([photos], values, entityOf, formats, {}, '/items/1');
    expect(shown).toMatchObject({ images: [{ src: '/items/1/images/a/384?v=1', width: 800, height: 600 }] });
    expect(withTitles([photos], values, entityOf, formats)).toEqual({ photos: null });
    // What a form just sent has only ids.
    expect(withTitles([photos], { photos: ['a'] }, entityOf, formats)).toEqual({ photos: null });
});

it('finds the galleries deleted with images', () => {
    const damage = { ...photos, id: 'damage' };
    const title: Property = { ...photos, id: 'title', kind: 'text' };
    const saved = [photos, damage, title];

    expect(deletedGalleries(saved, [damage], { photos: 3, damage: 2, title: 4 })).toEqual([
        { property: photos, count: 3 },
    ]);
    expect(deletedGalleries(saved, [], {})).toEqual([]);
});
