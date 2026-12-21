import { Head, router } from '@inertiajs/react';
import { useState } from 'react';

import { DeleteItemTypeDialog } from '@/components/item-types/delete-item-type-dialog';
import {
    EditHeaderDialog,
    EditLayoutDialog,
    EditNameDialog,
    EditPropertiesDialog,
} from '@/components/item-types/item-type-edit-dialogs';
import { ItemTypeGrid, ItemTypesEmpty } from '@/components/item-types/item-type-list';
import { ItemTypeWizard } from '@/components/item-types/item-type-wizard';
import AppLayout from '@/layouts/app-layout';
import { useTranslation } from '@/lib/i18n';
import type { ItemType } from '@/types';

type Props = {
    itemTypes: ItemType[];
    /** How many items have a value for each property, by property id; properties without any are left out. */
    propertyItemCounts: Record<string, number>;
};

export default function ItemTypes({ itemTypes, propertyItemCounts }: Props) {
    const t = useTranslation();
    // Dragging shows the new order at once, before the server has saved it.
    const [ordered, setOrdered] = useState(itemTypes);
    const [received, setReceived] = useState(itemTypes);
    const [creating, setCreating] = useState(false);
    const [renaming, setRenaming] = useState<ItemType | null>(null);
    const [editingProperties, setEditingProperties] = useState<ItemType | null>(null);
    const [editingHeader, setEditingHeader] = useState<ItemType | null>(null);
    const [editingLayout, setEditingLayout] = useState<ItemType | null>(null);
    const [deleting, setDeleting] = useState<ItemType | null>(null);

    if (itemTypes !== received) {
        setReceived(itemTypes);
        setOrdered(itemTypes);
    }

    const reorder = (changed: ItemType[]) => {
        setOrdered(changed);
        router.put('/item-types/order', { ids: changed.map(({ id }) => id) }, { preserveScroll: true });
    };

    return (
        <AppLayout>
            <Head title={t('item_types.title')} />
            <div className="flex flex-wrap items-end justify-between gap-4">
                <div className="flex flex-col gap-1">
                    <h1 className="text-2xl font-semibold">{t('item_types.title')}</h1>
                    <p className="text-muted-foreground">{t('item_types.description')}</p>
                </div>
            </div>
            {ordered.length === 0 ? (
                <ItemTypesEmpty onCreate={() => setCreating(true)} />
            ) : (
                <ItemTypeGrid
                    itemTypes={ordered}
                    onReorder={reorder}
                    onCreate={() => setCreating(true)}
                    onEdit={setRenaming}
                    onEditProperties={setEditingProperties}
                    onEditHeader={setEditingHeader}
                    onEditLayout={setEditingLayout}
                    onDelete={setDeleting}
                />
            )}
            <ItemTypeWizard open={creating} onOpenChange={setCreating} onCreated={() => setCreating(false)} />
            <EditNameDialog
                itemType={renaming}
                onOpenChange={(open) => !open && setRenaming(null)}
                onSaved={() => setRenaming(null)}
            />
            <EditPropertiesDialog
                itemType={editingProperties}
                itemCounts={propertyItemCounts}
                onOpenChange={(open) => !open && setEditingProperties(null)}
                onSaved={() => setEditingProperties(null)}
            />
            <EditHeaderDialog
                itemType={editingHeader}
                onOpenChange={(open) => !open && setEditingHeader(null)}
                onSaved={() => setEditingHeader(null)}
            />
            <EditLayoutDialog
                itemType={editingLayout}
                onOpenChange={(open) => !open && setEditingLayout(null)}
                onSaved={() => setEditingLayout(null)}
            />
            <DeleteItemTypeDialog
                itemType={deleting}
                onOpenChange={(open) => !open && setDeleting(null)}
                onConfirm={(itemType) => router.delete(`/item-types/${itemType.id}`, { preserveScroll: true })}
            />
        </AppLayout>
    );
}
