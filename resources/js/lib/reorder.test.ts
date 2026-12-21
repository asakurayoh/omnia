import { describe, expect, it } from 'vite-plus/test';

import { keepsDrop, regroup } from '@/lib/reorder';

type MoveEvent = Parameters<typeof regroup>[2];

type Entry = { property: string; prefix: string; suffix: string };

function entry(property: string, prefix = '', suffix = ''): Entry {
    return { property, prefix, suffix };
}

/**
 * A drag of `source` over `target`, a chip or a zone, as dnd-kit reports it: the pointer above or below the target's
 * center decides whether the chip goes before or after it, or at the start or the end of a zone.
 */
function dragOver(source: string, target: string, { below = false, canceled = false } = {}): MoveEvent {
    return {
        operation: {
            source: { id: source, manager: { dragOperation: { position: { current: { x: 0, y: below ? 20 : 0 } } } } },
            target: { id: target, shape: { center: { x: 0, y: 10 } } },
            canceled,
        },
    } as unknown as MoveEvent;
}

const zones = {
    title: [entry('name')],
    subtitle: [entry('author'), entry('year', '(', ')')],
};

const order = (groups: Record<string, Entry[]>) =>
    Object.fromEntries(
        Object.entries(groups).map(([name, entries]) => [name, entries.map(({ property }) => property)]),
    );

const moved = (event: MoveEvent) => regroup(zones, ({ property }) => property, event);

describe('regroup', () => {
    it('reorders within a zone', () => {
        expect(order(moved(dragOver('year', 'author')))).toEqual({ title: ['name'], subtitle: ['year', 'author'] });
    });

    it('moves from the subtitle to the title, before or after the chip it is dropped on', () => {
        expect(order(moved(dragOver('author', 'name')))).toEqual({ title: ['author', 'name'], subtitle: ['year'] });
        expect(order(moved(dragOver('author', 'name', { below: true })))).toEqual({
            title: ['name', 'author'],
            subtitle: ['year'],
        });
    });

    it('moves from the title to the subtitle', () => {
        expect(order(moved(dragOver('name', 'year')))).toEqual({ title: [], subtitle: ['author', 'name', 'year'] });
    });

    it('moves into an empty zone', () => {
        const empty = { title: [entry('name'), entry('author')], subtitle: [] };

        expect(order(regroup(empty, ({ property }) => property, dragOver('author', 'subtitle')))).toEqual({
            title: ['name'],
            subtitle: ['author'],
        });
    });

    it('puts an entry dropped on a zone, rather than on a chip, at the end of the zone', () => {
        expect(order(moved(dragOver('author', 'title')))).toEqual({ title: ['name', 'author'], subtitle: ['year'] });
        expect(order(moved(dragOver('name', 'subtitle')))).toEqual({ title: [], subtitle: ['author', 'year', 'name'] });
        expect(order(moved(dragOver('author', 'subtitle')))).toEqual({ title: ['name'], subtitle: ['year', 'author'] });
    });

    it('keeps the prefix and the suffix of a moved entry', () => {
        expect(moved(dragOver('year', 'name', { below: true })).title).toEqual([
            entry('name'),
            entry('year', '(', ')'),
        ]);
    });

    it('changes nothing when the drag is canceled', () => {
        expect(moved(dragOver('author', 'title', { canceled: true }))).toEqual(zones);
    });

    it('changes nothing over a target that is not one of the zones or their chips', () => {
        expect(moved(dragOver('author', 'publisher'))).toEqual(zones);
    });
});

describe('keepsDrop', () => {
    const card = { left: 0, right: 100, top: 0, bottom: 50 };

    it('keeps a pointer drop inside the card', () => {
        expect(keepsDrop({ canceled: false, keyboard: false, point: { x: 40, y: 20 } }, card)).toBe(true);
        expect(keepsDrop({ canceled: false, keyboard: false, point: { x: 100, y: 50 } }, card)).toBe(true);
    });

    it('refuses a pointer drop outside the card, over another template', () => {
        expect(keepsDrop({ canceled: false, keyboard: false, point: { x: 40, y: 80 } }, card)).toBe(false);
        expect(keepsDrop({ canceled: false, keyboard: false, point: { x: 140, y: 20 } }, card)).toBe(false);
    });

    it('refuses a canceled drop', () => {
        expect(keepsDrop({ canceled: true, keyboard: false, point: { x: 40, y: 20 } }, card)).toBe(false);
        expect(keepsDrop({ canceled: true, keyboard: true, point: { x: 40, y: 20 } }, card)).toBe(false);
    });

    it('keeps a keyboard drop wherever its point is', () => {
        expect(keepsDrop({ canceled: false, keyboard: true, point: { x: 40, y: 80 } }, card)).toBe(true);
    });
});
