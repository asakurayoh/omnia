import { router } from '@inertiajs/react';

import { DeleteDialog } from '@/components/delete-dialog';
import { itemTitle, losingLinksText, toastItem } from '@/components/items/item-title';
import { rememberDeleted } from '@/hooks/use-deleted-records';
import type { EntityLinks } from '@/hooks/use-entity-links';
import { useTranslation } from '@/lib/i18n';
import { losingLinks } from '@/lib/item-links';
import type { Item, ItemType } from '@/types';

/** An item with its type, to delete it. */
export type ItemTarget = { item: Item; itemType: ItemType };

/** Deletes an item, from its card or its page, once it's confirmed. */
export function DeleteItemDialog({
    target,
    links,
    back,
    onClose,
}: {
    target: ItemTarget | null;
    links: EntityLinks;
    /** The list to go back to, from the page of the item, whose place it takes in the history. */
    back?: string;
    onClose: () => void;
}) {
    const t = useTranslation();
    const titleValues = ({ item, itemType }: ItemTarget) => links.named(itemType.properties, item.values);

    const remove = (target: ItemTarget) =>
        router.delete(`/items/${target.item.id}`, {
            ...(back === undefined ? { preserveScroll: true } : { data: { back }, replace: true }),
            onSuccess: () => {
                rememberDeleted([target.item.id]);
                toastItem('deleted', target.itemType, titleValues(target), t);
            },
        });

    return (
        <DeleteDialog
            target={target}
            title={(target) => t('items.delete_title', { name: itemTitle(target.itemType, titleValues(target), t) })}
            description={({ item }) =>
                [t('items.delete_description'), losingLinksText(losingLinks([item]), t)].filter(Boolean).join(' ')
            }
            onOpenChange={(open) => !open && onClose()}
            onConfirm={remove}
        />
    );
}
