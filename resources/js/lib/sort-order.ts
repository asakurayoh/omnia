import { putJson } from '@/lib/fetch-json';
import type { Translate, TranslationKey } from '@/lib/i18n';
import type { ListSort, PropertyKind, SortChoice, SortDirection, SortOrder } from '@/types';

/** The order of a list: what its choices are called, and how it's remembered. The server names them in the address. */

type DirectionNames = Record<SortDirection, TranslationKey>;

const letters: DirectionNames = { asc: 'sort.a_to_z', desc: 'sort.z_to_a' };

const directionNames: Record<PropertyKind, DirectionNames> = {
    text: letters,
    long_text: letters,
    url: letters,
    entity: letters,
    // Never sortable.
    gallery: letters,
    item: letters,
    number: { asc: 'sort.0_to_9', desc: 'sort.9_to_0' },
    date: { asc: 'sort.oldest', desc: 'sort.newest' },
    boolean: { asc: 'common.no', desc: 'common.yes' },
};

/** What a list is sorted by: the server leaves the name of the fixed choices to the page. */
export function sortName({ by, label }: SortChoice, t: Translate): string {
    return label ?? t(by === 'title' ? 'sort.title' : 'sort.created');
}

/** Both directions of a choice, the one it starts with first: “A to Z” and “Z to A”. */
export function directionsOf({ kind, direction }: SortChoice, t: Translate): { value: SortDirection; label: string }[] {
    const directions: SortDirection[] = direction === 'asc' ? ['asc', 'desc'] : ['desc', 'asc'];

    return directions.map((value) => ({ value, label: t(directionNames[kind][value]) }));
}

/** The order of a list whose choice changes: it starts in its usual direction. */
export function orderBy(choices: SortChoice[], by: string): SortOrder | undefined {
    const choice = choices.find((choice) => choice.by === by);

    return choice && { by, direction: choice.direction };
}

/** Every choice in both directions, for a single select: “Title, A to Z” or “Date added, newest”. */
export function everyOrder({ choices }: ListSort, t: Translate): { value: string; label: string; order: SortOrder }[] {
    return choices.flatMap((choice) =>
        directionsOf(choice, t).map(({ value, label }) => {
            const order = { by: choice.by, direction: value };
            // “A to Z” names letters; the others are words, inside a sentence here.
            const direction = choice.kind === 'date' || choice.kind === 'boolean' ? label.toLowerCase() : label;

            return {
                value: orderKey(order),
                label: t('sort.with_direction', { name: sortName(choice, t), direction }),
                order,
            };
        }),
    );
}

/** The order as the value of a select. */
export function orderKey({ by, direction }: SortOrder): string {
    return `${by}:${direction}`;
}

/** The list of an item type, that of an entity type, or that of every item without either. */
export type SortedList = { item_type_id?: string; entity_type_id?: string };

/** The last order on its way to the server: another waits for it, so that the last one chosen stays. */
let saving: Promise<unknown> = Promise.resolve();

/**
 * Remembers the order that the user chose for a list, beside the visit that shows it. The list is already sorted if this
 * fails: only the next visit without an order in its address would miss it.
 */
export function rememberOrder(list: SortedList, { by, direction }: SortOrder): void {
    const save = () => putJson('/sort-order', { ...list, sort: by, direction }).catch(() => undefined);

    saving = saving.then(save);
}
