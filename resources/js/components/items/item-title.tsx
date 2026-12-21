import { toast } from '@ui-sdk/react/toast';

import type { Translate } from '@/lib/i18n';
import { type Rendered, renderHeader, untitled, type Values } from '@/lib/item-header';
import { capitalize, lowercaseName, nameForm } from '@/lib/text';
import type { Gender, ItemType } from '@/types';

/** The title of the form for a new item of a type, like « Nouvel album » in French. */
export function newItemTitle({ singular, gender }: { singular: string; gender: Gender }, t: Translate): string {
    const name = lowercaseName(singular.trim());

    return t(`items.new_${nameForm(name, gender, t.locale)}`, { name });
}

/** The title of an item whose header rendered as `rendered`, or “Untitled book” when no template is usable. */
export function titleOf(itemType: ItemType, rendered: Rendered | null, t: Translate): string {
    return rendered?.title ?? untitled(itemType.singular, t);
}

/** The item's title from its type's header, or “Untitled book” when no template is usable. */
export function itemTitle(itemType: ItemType, values: Values, t: Translate): string {
    return titleOf(itemType, renderHeader(itemType.header.templates, values), t);
}

/**
 * “Book **Dune** added.”, in the gender of its type. The page shows it rather than the server, since only
 * `renderHeader` gives an item its title.
 */
export function toastItem(outcome: 'added' | 'saved' | 'deleted', itemType: ItemType, values: Values, t: Translate) {
    toast.success(
        t.rich(`items.${outcome}_${itemType.gender}`, {
            type: capitalize(itemType.singular.trim()),
            name: <strong className="font-semibold">{itemTitle(itemType, values, t)}</strong>,
        }),
    );
}
