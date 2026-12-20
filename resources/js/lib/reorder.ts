import { move } from '@dnd-kit/helpers';

type MoveEvent = Parameters<typeof move>[1];

/** The items in the order a drag left them in, each told apart by its `key`. */
export function reorder<T>(items: T[], key: (item: T) => string, event: MoveEvent): T[] {
    const keys = move(items.map(key), event);

    return keys.flatMap((moved) => items.filter((item) => key(item) === moved));
}
