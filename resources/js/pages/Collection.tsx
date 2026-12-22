import { Head, Link, router, usePage } from '@inertiajs/react';
import { LibraryIcon, PlusIcon, ShapesIcon } from 'lucide-react';
import { useState } from 'react';

import { DeleteDialog } from '@/components/delete-dialog';
import { EmptyState } from '@/components/empty-state';
import { ItemCard } from '@/components/items/item-card';
import { itemTitle, toastItem } from '@/components/items/item-title';
import { ItemTypePicker } from '@/components/items/item-type-picker';
import { Pagination } from '@/components/pagination';
import { Button } from '@/components/ui/button';
import { ValuesDialog, type ValuesDialogTarget } from '@/components/values-dialog';
import { EntityLinksContext, useEntityLinks } from '@/hooks/use-entity-links';
import AppLayout from '@/layouts/app-layout';
import type { EntityTitles } from '@/lib/entity-links';
import { useTranslation } from '@/lib/i18n';
import { savedImage } from '@/lib/images';
import type { EntityType, Item, ItemType, Paginator, SharedProps } from '@/types';

type DeleteTarget = { item: Item; itemType: ItemType };

type Props = {
    /** Every item type, in the administrator's order, with its properties and header. */
    itemTypes: ItemType[];
    /** Every entity type, with its properties and header. */
    entityTypes: EntityType[];
    /** A page of the user's items, newest first. */
    items: Paginator<Item>;
    /** The titles of the entities of `items`. */
    entityTitles: EntityTitles;
};

export default function Collection({ itemTypes, entityTypes, items, entityTitles }: Props) {
    const t = useTranslation();
    const links = useEntityLinks(entityTypes, entityTitles);
    const titleValuesOf = (item: Item, itemType: ItemType) => links.named(itemType.properties, item.values);
    const { auth } = usePage<SharedProps>().props;
    const canManageItemTypes = auth.user?.permissions.includes('manage item types') ?? false;
    const types = new Map(itemTypes.map((itemType) => [itemType.id, itemType]));
    const [choosing, setChoosing] = useState(false);
    const [editing, setEditing] = useState<ValuesDialogTarget | null>(null);
    const [deleting, setDeleting] = useState<DeleteTarget | null>(null);

    // With a single type, there is nothing to choose.
    const add = () => (itemTypes.length === 1 ? setEditing({ type: itemTypes[0] }) : setChoosing(true));

    const addButton = (
        <Button onClick={add}>
            <PlusIcon />
            {t('items.add')}
        </Button>
    );

    const remove = ({ item, itemType }: DeleteTarget) =>
        router.delete(`/items/${item.id}`, {
            preserveScroll: true,
            onSuccess: () => toastItem('deleted', itemType, titleValuesOf(item, itemType), t),
        });

    return (
        <AppLayout>
            <Head title={t('collection.title')} />
            {items.total === 0 ? (
                <>
                    <h1 className="text-2xl font-semibold">{t('collection.title')}</h1>
                    {itemTypes.length === 0 ? (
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
                            title={t('collection.empty_title')}
                            description={t('collection.empty_description')}
                        >
                            {addButton}
                        </EmptyState>
                    )}
                </>
            ) : (
                <div className="flex w-full max-w-prose flex-col gap-6">
                    <div className="flex flex-wrap items-end justify-between gap-4">
                        <h1 className="text-2xl font-semibold">{t('collection.title')}</h1>
                        {addButton}
                    </div>
                    <ul className="flex flex-col gap-4">
                        {items.data.map((item) => {
                            const itemType = types.get(item.item_type_id);
                            if (!itemType) return null;

                            return (
                                <ItemCard
                                    key={item.id}
                                    titleValues={titleValuesOf(item, itemType)}
                                    values={links.detailed(itemType.properties, item.values)}
                                    image={item.image && savedImage(`/items/${item.id}`, item.image)}
                                    itemType={itemType}
                                    onEdit={() => setEditing({ type: itemType, record: item })}
                                    onDelete={() => setDeleting({ itemType, item })}
                                />
                            );
                        })}
                    </ul>
                    <Pagination paginator={items} preserveScroll={false} />
                </div>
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
                />
            </EntityLinksContext>
            <DeleteDialog
                target={deleting}
                title={({ item, itemType }) =>
                    t('items.delete_title', { name: itemTitle(itemType, titleValuesOf(item, itemType), t) })
                }
                description={() => t('items.delete_description')}
                onOpenChange={(open) => !open && setDeleting(null)}
                onConfirm={remove}
            />
        </AppLayout>
    );
}
