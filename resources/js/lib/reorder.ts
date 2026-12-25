import { move } from '@dnd-kit/helpers';
import type { DragDropEventHandlers } from '@dnd-kit/react';

type MoveEvent = Parameters<typeof move>[1];

type DropEvent = Parameters<DragDropEventHandlers['onDragEnd']>[0];

type Point = { x: number; y: number };

type Box = { left: number; right: number; top: number; bottom: number };

/** The items in the order a drag left them in, each told apart by its `key`. */
export function reorder<T>(items: T[], key: (item: T) => string, event: MoveEvent): T[] {
    return byKeys(move(items.map(key), event), items, key);
}

/**
 * Linked lists, like the zones of a template, in the order a drag left them in: within a list or from one to another.
 * A list's droppable has the list's name as its id: an item dropped there, rather than on another item, goes at the
 * end of the list.
 */
export function regroup<G extends string, T>(
    groups: Record<G, T[]>,
    key: (item: T) => string,
    event: MoveEvent,
): Record<G, T[]> {
    const { source, target, canceled } = event.operation;
    const names = Object.keys(groups) as G[];
    const items = names.flatMap((name) => groups[name]);
    const keys = Object.fromEntries(names.map((name) => [name, groups[name].map(key)])) as Record<G, string[]>;
    const list = names.find((name) => name === target?.id);
    const moved = list && source && !canceled ? toEnd(keys, String(source.id), list) : move(keys, event);

    return Object.fromEntries(names.map((name) => [name, byKeys(moved[name], items, key)])) as Record<G, T[]>;
}

function toEnd<G extends string>(keys: Record<G, string[]>, moved: string, list: G): Record<G, string[]> {
    const names = Object.keys(keys) as G[];
    if (!names.some((name) => keys[name].includes(moved))) return keys;

    return Object.fromEntries(
        names.map((name) => {
            const others = keys[name].filter((other) => other !== moved);

            return [name, name === list ? [...others, moved] : others];
        }),
    ) as Record<G, string[]>;
}

function byKeys<T>(keys: string[], items: T[], key: (item: T) => string): T[] {
    return keys.flatMap((moved) => items.filter((item) => key(item) === moved));
}

/** A drop as `keepsDrop` reads it. */
export function dropOf({
    canceled,
    operation: { activatorEvent, position },
}: DropEvent): Parameters<typeof keepsDrop>[0] {
    return { canceled, keyboard: activatorEvent instanceof window.KeyboardEvent, point: position.current };
}

/**
 * Whether a drop keeps what the drag did: it isn't canceled, and a pointer is released inside `area`, the lists'
 * container. Elsewhere, the lists go back to how they were. A keyboard drag only goes from one target to another.
 */
export function keepsDrop(drop: { canceled: boolean; keyboard: boolean; point: Point }, area: Box): boolean {
    if (drop.canceled) return false;
    if (drop.keyboard) return true;

    const { x, y } = drop.point;

    return x >= area.left && x <= area.right && y >= area.top && y <= area.bottom;
}
