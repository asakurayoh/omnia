import { describe, expect, it } from 'vite-plus/test';

import { swipeStep } from '@/lib/swipes';

describe('swipeStep', () => {
    const from = { x: 200, y: 300 };

    it('goes to the next image to the left, and to the previous one to the right', () => {
        expect(swipeStep(from, { x: 120, y: 310 })).toBe(1);
        expect(swipeStep(from, { x: 280, y: 290 })).toBe(-1);
    });

    it('ignores a tap, a short move and one that goes up or down', () => {
        expect(swipeStep(from, from)).toBe(0);
        expect(swipeStep(from, { x: 170, y: 300 })).toBe(0);
        expect(swipeStep(from, { x: 140, y: 400 })).toBe(0);
    });
});
