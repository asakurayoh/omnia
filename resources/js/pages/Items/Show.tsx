import { Head, router } from '@inertiajs/react';
import { PencilIcon } from 'lucide-react';
import { useState } from 'react';

import { HistoryButton } from '@/components/activity-log/history-button';
import { HistoryDialog, type HistoryTarget } from '@/components/activity-log/history-dialog';
import { CardHeading } from '@/components/card-heading';
import { DeleteButton } from '@/components/delete-button';
import { EntityHrefContext } from '@/components/entities/entity-link';
import { DeleteItemDialog, type ItemTarget } from '@/components/items/delete-item-dialog';
import { PageImage } from '@/components/items/item-image';
import { ItemProperties } from '@/components/items/item-properties';
import { itemTitle } from '@/components/items/item-title';
import { RecordPage } from '@/components/record-page';
import { Button } from '@/components/ui/button';
import { ValuesDialog, type ValuesDialogTarget } from '@/components/values-dialog';
import { useDeletedRecords } from '@/hooks/use-deleted-records';
import { EntityLinksContext, useEntityLinks } from '@/hooks/use-entity-links';
import { useWayBack } from '@/hooks/use-way-back';
import { appLayout } from '@/layouts/page-layouts';
import { entityPages, type LinkedEntities } from '@/lib/entity-links';
import { useTranslation } from '@/lib/i18n';
import { labelsById, type LinkedItems } from '@/lib/item-links';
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
    /** The items that `item` links to, by id. */
    linkedItems: LinkedItems;
};

export default function Show({ item, itemType, entityTypes, linkedEntities, linkedItems }: Props) {
    const t = useTranslation();
    const links = useEntityLinks(entityTypes, linkedEntities, linkedItems);
    const [editing, setEditing] = useState<ValuesDialogTarget | null>(null);
    const [deleting, setDeleting] = useState<ItemTarget | null>(null);
    const [history, setHistory] = useState<HistoryTarget | null>(null);
    const path = `/items/${item.id}`;
    const back = useWayBack(path, [
        { href: '/', label: t('nav.all_items') },
        { href: `/collection/${itemType.slug}`, label: itemType.plural },
    ]);
    const titleValues = links.named(itemType.properties, item.values);
    const name = itemTitle(itemType, titleValues, t);

    useDeletedRecords([item.id], () => router.visit(back.href, { replace: true }));
    useDeletedRecords([...Object.keys(linkedItems), ...Object.keys(linkedEntities)], () => router.reload());

    return (
        <>
            <Head title={name} />
            <EntityHrefContext value={entityPages(entityTypes, itemType.properties)}>
                <RecordPage
                    back={back}
                    image={<PageImage image={item.image && savedImage(path, item.image)} name={name} />}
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
                            <DeleteButton onClick={() => setDeleting({ item, itemType })} />
                        </>
                    }
                    record={item}
                >
                    <ItemProperties
                        large
                        areas={itemType.layout}
                        labels={labelsById(itemType.properties)}
                        name={name}
                        values={links.detailed(itemType.properties, item.values, itemType.layout?.fields, path)}
                        className="border-t pt-6"
                    />
                </RecordPage>
            </EntityHrefContext>
            <EntityLinksContext value={links}>
                <ValuesDialog
                    family="items"
                    target={editing}
                    onOpenChange={(open) => !open && setEditing(null)}
                    onSaved={() => setEditing(null)}
                />
            </EntityLinksContext>
            <DeleteItemDialog target={deleting} links={links} back={back.href} onClose={() => setDeleting(null)} />
            <HistoryDialog target={history} onClose={() => setHistory(null)} />
        </>
    );
}

Show.layout = appLayout;
