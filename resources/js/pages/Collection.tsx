import { Head, router } from '@inertiajs/react';
import { LibraryIcon } from 'lucide-react';
import { useState } from 'react';

import { HistoryDialog, type HistoryTarget } from '@/components/activity-log/history-dialog';
import { DeleteDialog } from '@/components/delete-dialog';
import { EmptyState } from '@/components/empty-state';
import { PropertyFilteredList } from '@/components/filters/property-filtered-list';
import { AddItemButton, ItemDialog } from '@/components/items/add-item';
import { EntityFilter, NoItemOfEntity } from '@/components/items/entity-filter';
import { ItemCard } from '@/components/items/item-card';
import { emptyTitle, itemTitle, toastItem } from '@/components/items/item-title';
import { NoItemTypes } from '@/components/items/no-item-types';
import { Pagination } from '@/components/pagination';
import type { ValuesDialogTarget } from '@/components/values-dialog';
import { useEntityLinks } from '@/hooks/use-entity-links';
import { appLayout } from '@/layouts/page-layouts';
import type { LinkedEntities } from '@/lib/entity-links';
import { useTranslation } from '@/lib/i18n';
import { savedImage } from '@/lib/images';
import type { AppliedFilters, Entity, EntityType, Item, ItemType, ListSort, Paginator } from '@/types';

type DeleteTarget = { item: Item; itemType: ItemType };

type Props = {
    /** The type whose items the page shows, or `null` for every item. */
    itemTypeId: string | null;
    /** The entity whose items the page shows, or `null` for every item. */
    entity: Entity | null;
    /** Every item type, in the administrator's order, with its properties and header. */
    itemTypes: ItemType[];
    /** Every entity type, with its properties and header. */
    entityTypes: EntityType[];
    /** A page of the user's items, in the order of `sort`. */
    items: Paginator<Item>;
    /** The entities of `items`, and `entity`, by id. */
    linkedEntities: LinkedEntities;
    /** Those that `items` match, on the page of a type. */
    filters: AppliedFilters;
    sort: ListSort;
};

export default function Collection({
    itemTypeId,
    entity,
    itemTypes,
    entityTypes,
    items,
    linkedEntities,
    filters,
    sort,
}: Props) {
    const t = useTranslation();
    const links = useEntityLinks(entityTypes, linkedEntities);
    const titleValuesOf = (item: Item, itemType: ItemType) => links.named(itemType.properties, item.values);
    const nameOf = (item: Item, itemType: ItemType) => itemTitle(itemType, titleValuesOf(item, itemType), t);
    const types = new Map(itemTypes.map((itemType) => [itemType.id, itemType]));
    const [editing, setEditing] = useState<ValuesDialogTarget | null>(null);
    const [deleting, setDeleting] = useState<DeleteTarget | null>(null);
    const [history, setHistory] = useState<HistoryTarget | null>(null);

    /** The page's type, when it shows only its items. */
    const shownType = itemTypes.find(({ id }) => id === itemTypeId);
    const title = shownType?.plural ?? t('collection.title');
    const shownEntityType = links.typeOf(entity?.entity_type_id);
    const entityName = entity && links.nameOf(entity.id, entity.entity_type_id);
    const entityFilter = shownEntityType && entityName && <EntityFilter type={shownEntityType} name={entityName} />;

    const addButton = (
        <AddItemButton itemTypes={itemTypes} shownType={shownType} onAdd={(type) => setEditing({ type })} />
    );

    const heading = (
        <>
            <div className="flex flex-wrap items-end justify-between gap-4">
                <h1 className="min-w-0 text-2xl font-semibold break-words">{title}</h1>
                {addButton}
            </div>
            {entityFilter}
        </>
    );
    const list = (
        <>
            <ul className="flex flex-col gap-4">
                {items.data.map((item) => {
                    const itemType = types.get(item.item_type_id);
                    if (!itemType) return null;
                    const name = nameOf(item, itemType);

                    return (
                        <ItemCard
                            key={item.id}
                            titleValues={titleValuesOf(item, itemType)}
                            values={links.detailed(itemType.properties, item.values, itemType.layout?.fields)}
                            image={item.image && savedImage(`/items/${item.id}`, item.image)}
                            itemType={itemType}
                            hideType={!!shownType}
                            name={name}
                            onEdit={() => setEditing({ type: itemType, record: item })}
                            onCopy={() => setEditing({ type: itemType, original: item })}
                            onShowHistory={() => setHistory({ path: `/items/${item.id}`, name })}
                            onDelete={() => setDeleting({ itemType, item })}
                        />
                    );
                })}
            </ul>
            <Pagination paginator={items} preserveScroll={false} />
        </>
    );

    const remove = ({ item, itemType }: DeleteTarget) =>
        router.delete(`/items/${item.id}`, {
            preserveScroll: true,
            onSuccess: () => toastItem('deleted', itemType, titleValuesOf(item, itemType), t),
        });

    return (
        <>
            <Head title={title} />
            {items.total === 0 && Object.keys(filters).length === 0 ? (
                <>
                    <h1 className="text-2xl font-semibold break-words">{title}</h1>
                    {entityFilter}
                    {entityName ? (
                        <NoItemOfEntity name={entityName} />
                    ) : itemTypes.length === 0 ? (
                        <NoItemTypes />
                    ) : (
                        <EmptyState
                            icon={LibraryIcon}
                            title={shownType ? emptyTitle(shownType, t) : t('collection.empty_title')}
                            description={t(
                                shownType
                                    ? `collection.empty_type_description_${shownType.gender}`
                                    : 'collection.empty_description',
                            )}
                        >
                            {addButton}
                        </EmptyState>
                    )}
                </>
            ) : (
                <PropertyFilteredList
                    type={shownType}
                    links={links}
                    list={shownType ? { item_type_id: shownType.id } : {}}
                    applied={filters}
                    sort={sort}
                    address={entity ? { entity: entity.id } : undefined}
                    total={items.total}
                    heading={heading}
                >
                    {list}
                </PropertyFilteredList>
            )}
            <ItemDialog links={links} target={editing} onChange={setEditing} />
            <DeleteDialog
                target={deleting}
                title={({ item, itemType }) => t('items.delete_title', { name: nameOf(item, itemType) })}
                description={() => t('items.delete_description')}
                onOpenChange={(open) => !open && setDeleting(null)}
                onConfirm={remove}
            />
            <HistoryDialog target={history} onClose={() => setHistory(null)} />
        </>
    );
}

Collection.layout = appLayout;
