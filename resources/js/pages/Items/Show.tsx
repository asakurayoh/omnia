import { Head, router } from '@inertiajs/react';
import { PencilIcon } from 'lucide-react';
import { useState } from 'react';

import { HistoryButton } from '@/components/activity-log/history-button';
import { HistoryDialog, type HistoryTarget } from '@/components/activity-log/history-dialog';
import { CardHeading } from '@/components/card-heading';
import { DeleteButton } from '@/components/delete-button';
import { DeleteDialog } from '@/components/delete-dialog';
import { ItemImage } from '@/components/items/item-image';
import { ItemProperties } from '@/components/items/item-properties';
import { itemTitle, toastItem } from '@/components/items/item-title';
import { RecordPage } from '@/components/record-page';
import { Button } from '@/components/ui/button';
import { ValuesDialog, type ValuesDialogTarget } from '@/components/values-dialog';
import { rememberDeleted, useDeletedItems } from '@/hooks/use-deleted-items';
import { EntityLinksContext, useEntityLinks } from '@/hooks/use-entity-links';
import { useWayBack } from '@/hooks/use-way-back';
import { appLayout } from '@/layouts/page-layouts';
import type { LinkedEntities } from '@/lib/entity-links';
import { useTranslation } from '@/lib/i18n';
import { savedImage } from '@/lib/images';
import type { EntityType, Item, ItemType } from '@/types';

type Props = {
    item: Item;
    /** Its type, with its properties, header and layout. The header marks its tab. */
    itemType: ItemType;
    /** Every entity type, with its properties and header. */
    entityTypes: EntityType[];
    /** The entities of `item`, by id. */
    linkedEntities: LinkedEntities;
};

export default function Show({ item, itemType, entityTypes, linkedEntities }: Props) {
    const t = useTranslation();
    const links = useEntityLinks(entityTypes, linkedEntities);
    const [editing, setEditing] = useState<ValuesDialogTarget | null>(null);
    const [deleting, setDeleting] = useState<Item | null>(null);
    const [history, setHistory] = useState<HistoryTarget | null>(null);
    const path = `/items/${item.id}`;
    const back = useWayBack(path, itemType);
    const titleValues = links.named(itemType.properties, item.values);
    const name = itemTitle(itemType, titleValues, t);

    const remove = () =>
        router.delete(path, {
            data: { back: back.href },
            // The list takes the place of this page in the history.
            replace: true,
            onSuccess: () => {
                rememberDeleted([item.id]);
                toastItem('deleted', itemType, titleValues, t);
            },
        });
    useDeletedItems([item.id], () => router.visit(back.href, { replace: true }));

    return (
        <>
            <Head title={name} />
            <RecordPage
                back={back}
                image={<ItemImage large image={item.image && savedImage(path, item.image)} />}
                heading={
                    <CardHeading
                        place="page"
                        singular={itemType.singular}
                        header={itemType.header}
                        values={titleValues}
                    />
                }
                actions={
                    <>
                        <Button
                            variant="outline"
                            size="sm"
                            className="mr-1"
                            onClick={() => setEditing({ type: itemType, record: item })}
                        >
                            <PencilIcon />
                            {t('common.edit')}
                        </Button>
                        <HistoryButton name={name} onClick={() => setHistory({ path, name })} />
                        <DeleteButton onClick={() => setDeleting(item)} />
                    </>
                }
                record={item}
            >
                <ItemProperties
                    areas={itemType.layout}
                    labels={new Map(itemType.properties.map(({ id, label }) => [id, label]))}
                    values={links.detailed(itemType.properties, item.values, itemType.layout?.fields)}
                    className="border-t pt-6"
                />
            </RecordPage>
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
                title={() => t('items.delete_title', { name })}
                description={() => t('items.delete_description')}
                onOpenChange={(open) => !open && setDeleting(null)}
                onConfirm={remove}
            />
            <HistoryDialog target={history} onClose={() => setHistory(null)} />
        </>
    );
}

Show.layout = appLayout;
