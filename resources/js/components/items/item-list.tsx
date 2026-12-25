import type { HistoryTarget } from '@/components/activity-log/history-dialog';
import type { ItemTarget } from '@/components/items/delete-item-dialog';
import { ItemCard } from '@/components/items/item-card';
import type { Selecting } from '@/components/items/select-button';
import { itemTitle } from '@/components/items/item-title';
import { useLargerImages } from '@/components/larger-image';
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
    selectingOf?: (item: Item) => Selecting;
    onEdit: (target: ValuesDialogTarget) => void;
    onShowHistory: (target: HistoryTarget) => void;
    onDelete: (target: ItemTarget) => void;
}) {
    const t = useTranslation();
    const types = new Map(itemTypes.map((itemType) => [itemType.id, itemType]));

    const cards = items.flatMap((item) => {
        const itemType = types.get(item.item_type_id);
        if (!itemType) return [];
        const path = `/items/${item.id}`;
        const titleValues = links.named(itemType.properties, item.values);

        return {
            item,
            itemType,
            path,
            titleValues,
            name: itemTitle(itemType, titleValues, t),
            image: item.image && savedImage(path, item.image),
        };
    });
    const larger = useLargerImages(cards.flatMap(({ image, name }) => (image ? { image, title: name } : [])));

    return (
        <>
            <ul className="flex flex-col gap-4">
                {cards.map(({ item, itemType, path, titleValues, name, image }) => (
                    <ItemCard
                        key={item.id}
                        path={path}
                        titleValues={titleValues}
                        values={links.detailed(itemType.properties, item.values, itemType.layout?.fields, path)}
                        image={image}
                        itemType={itemType}
                        hideType={hideType}
                        name={name}
                        selecting={selectingOf?.(item)}
                        onOpenImage={larger.open}
                        onEdit={() => onEdit({ type: itemType, record: item })}
                        onCopy={() => onEdit({ type: itemType, original: item })}
                        onShowHistory={() => onShowHistory({ path, name })}
                        onDelete={() => onDelete({ itemType, item })}
                    />
                ))}
            </ul>
            {larger.dialog}
        </>
    );
}
