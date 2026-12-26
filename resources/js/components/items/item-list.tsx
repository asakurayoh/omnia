import type { HistoryTarget } from '@/components/activity-log/history-dialog';
import type { ItemTarget } from '@/components/items/delete-item-dialog';
import { ItemCard } from '@/components/items/item-card';
import { itemTitle } from '@/components/items/item-title';
import type { ValuesDialogTarget } from '@/components/values-dialog';
import type { EntityLinks } from '@/hooks/use-entity-links';
import { useTranslation } from '@/lib/i18n';
import { savedImage } from '@/lib/images';
import type { Item, ItemType } from '@/types';

/** The cards of some of the user's items. The page opens the dialogs of their actions. */
export function ItemList({
    items,
    itemTypes,
    links,
    hideType,
    selectingOf,
    onEdit,
    onShowHistory,
    onDelete,
}: {
    items: Item[];
    itemTypes: ItemType[];
    links: EntityLinks;
    /** On the page of a type, which already says it. */
    hideType?: boolean;
    /** While the user selects items: whether this one is, with what changes it. */
    selectingOf?: (item: Item) => { selected: boolean; onToggle: () => void };
    onEdit: (target: ValuesDialogTarget) => void;
    onShowHistory: (target: HistoryTarget) => void;
    onDelete: (target: ItemTarget) => void;
}) {
    const t = useTranslation();
    const types = new Map(itemTypes.map((itemType) => [itemType.id, itemType]));

    return (
        <ul className="flex flex-col gap-4">
            {items.map((item) => {
                const itemType = types.get(item.item_type_id);
                if (!itemType) return null;
                const path = `/items/${item.id}`;
                const titleValues = links.named(itemType.properties, item.values);
                const name = itemTitle(itemType, titleValues, t);

                return (
                    <ItemCard
                        key={item.id}
                        path={path}
                        titleValues={titleValues}
                        values={links.detailed(itemType.properties, item.values, itemType.layout?.fields, path)}
                        image={item.image && savedImage(path, item.image)}
                        itemType={itemType}
                        hideType={hideType}
                        name={name}
                        selecting={selectingOf?.(item)}
                        onEdit={() => onEdit({ type: itemType, record: item })}
                        onCopy={() => onEdit({ type: itemType, original: item })}
                        onShowHistory={() => onShowHistory({ path, name })}
                        onDelete={() => onDelete({ itemType, item })}
                    />
                );
            })}
        </ul>
    );
}
