import { Head, Link, router, usePage } from '@inertiajs/react';
import { LibraryIcon, PlusIcon, ShapesIcon } from 'lucide-react';
import { useState } from 'react';

import { HistoryDialog, type HistoryTarget } from '@/components/activity-log/history-dialog';
import { DeleteDialog } from '@/components/delete-dialog';
import { EmptyState } from '@/components/empty-state';
import { PropertyFilteredList } from '@/components/filters/property-filtered-list';
import { EntityFilter, NoItemOfEntity } from '@/components/items/entity-filter';
import { ItemCard } from '@/components/items/item-card';
import { addText, emptyTitle, itemTitle, toastItem } from '@/components/items/item-title';
import { ItemTypePicker } from '@/components/items/item-type-picker';
import { Pagination } from '@/components/pagination';
import { Button } from '@/components/ui/button';
import { ValuesDialog, type ValuesDialogTarget } from '@/components/values-dialog';
import { EntityLinksContext, useEntityLinks } from '@/hooks/use-entity-links';
import { appLayout } from '@/layouts/page-layouts';
import type { LinkedEntities } from '@/lib/entity-links';
import { useTranslation } from '@/lib/i18n';
import { savedImage } from '@/lib/images';
import type { AppliedFilters, Entity, EntityType, Item, ItemType, ListSort, Paginator, SharedProps } from '@/types';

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
    const { auth } = usePage<SharedProps>().props;
    const canManageItemTypes = auth.user?.permissions.includes('manage item types') ?? false;
    const types = new Map(itemTypes.map((itemType) => [itemType.id, itemType]));
    const [choosing, setChoosing] = useState(false);
    const [editing, setEditing] = useState<ValuesDialogTarget | null>(null);
    const [deleting, setDeleting] = useState<DeleteTarget | null>(null);
    const [history, setHistory] = useState<HistoryTarget | null>(null);

    /** The page's type, when it shows only its items. */
    const shownType = itemTypes.find(({ id }) => id === itemTypeId);
    const title = shownType?.plural ?? t('collection.title');
    const shownEntityType = links.typeOf(entity?.entity_type_id);
    const entityName = entity && links.nameOf(entity.id, entity.entity_type_id);
    const entityFilter = shownEntityType && entityName && <EntityFilter type={shownEntityType} name={entityName} />;

    // On the page of a type, or with a single type, there is nothing to choose.
    const typeToAdd = shownType ?? (itemTypes.length === 1 ? itemTypes[0] : undefined);
    const add = () => (typeToAdd ? setEditing({ type: typeToAdd }) : setChoosing(true));

    const addButton = (
        // The long name of a type wraps rather than widens the page.
        <Button onClick={add} className="h-auto min-h-9 max-w-full whitespace-normal">
            <PlusIcon />
            {shownType ? addText(shownType, t) : t('items.add')}
        </Button>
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
                        <EmptyState
                            icon={ShapesIcon}
                            title={t('item_types.empty_title')}
                            description={t(
                                canManageItemTypes ? 'collection.no_item_types_create' : 'collection.no_item_types_ask',
                            )}
                        >
                            {canManageItemTypes && (
                                <Button render={<Link href="/item-types" />}>
                                    <PlusIcon />
                                    {t('item_types.create_first')}
                                </Button>
                            )}
                        </EmptyState>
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
            <ItemTypePicker
                open={choosing}
                itemTypes={itemTypes}
                onOpenChange={setChoosing}
                onPick={(itemType) => {
                    setChoosing(false);
                    setEditing({ type: itemType });
                }}
            />
            <EntityLinksContext value={links}>
                <ValuesDialog
                    family="items"
                    target={editing}
                    onOpenChange={(open) => !open && setEditing(null)}
                    onSaved={() => setEditing(null)}
                    onAddNext={setEditing}
                />
            </EntityLinksContext>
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
