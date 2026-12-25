import { Head, Link, router, usePage } from '@inertiajs/react';
import { PencilIcon } from 'lucide-react';
import { type ReactNode, useState } from 'react';

import { HistoryButton } from '@/components/activity-log/history-button';
import { HistoryDialog, type HistoryTarget } from '@/components/activity-log/history-dialog';
import { CardHeading } from '@/components/card-heading';
import { DeleteButton } from '@/components/delete-button';
import { DeleteEntityDialog, type EntityUses } from '@/components/entities/delete-entity-dialog';
import { EntityProperties } from '@/components/entities/entity-card';
import { EntityHrefContext } from '@/components/entities/entity-link';
import { LinkedEntityList } from '@/components/entities/linked-entity-list';
import { DeleteItemDialog, type ItemTarget } from '@/components/items/delete-item-dialog';
import { PageImage } from '@/components/items/item-image';
import { ItemList } from '@/components/items/item-list';
import { itemTitle } from '@/components/items/item-title';
import { Pagination } from '@/components/pagination';
import { RecordPage } from '@/components/record-page';
import { TabLink } from '@/components/tab-link';
import { Button } from '@/components/ui/button';
import { ValuesDialog, type ValuesDialogTarget } from '@/components/values-dialog';
import { useDeletedRecords } from '@/hooks/use-deleted-records';
import { EntityLinksContext, useEntityLinks } from '@/hooks/use-entity-links';
import { useWayBack } from '@/hooks/use-way-back';
import { appLayout } from '@/layouts/page-layouts';
import { entityPages, type LinkedEntities } from '@/lib/entity-links';
import { useTranslation } from '@/lib/i18n';
import type { LinkedItems } from '@/lib/item-links';
import { savedImage } from '@/lib/images';
import { cn } from '@/lib/utils';
import type { Entity, EntityType, Item, ItemType, Paginator, SharedProps } from '@/types';

type Props = EntityUses & {
    entity: Entity;
    /** Its type, with its properties, header and layout. */
    entityType: EntityType;
    /** Every entity type, with its properties and header. */
    entityTypes: EntityType[];
    /** Every item type, the same way. */
    itemTypes: ItemType[];
    /** Those that `entity`, `items` and `entities` link to, by id. */
    linkedEntities: LinkedEntities;
    /** The items that `items` link to, by id. */
    linkedItems: LinkedItems;
    /** A page of the user's own items that use the entity, by title, while their list is the open one. */
    items: Paginator<Item> | null;
    /** A page of the entities that link to it, by type then by title, the same way. */
    entities: Paginator<Entity> | null;
    /** How many of the user's own items use it, by its id, which isn't there without any. */
    ownItemCounts: Record<string, number>;
};

export default function Show({
    entity,
    entityType,
    entityTypes,
    itemTypes,
    linkedEntities,
    linkedItems,
    items,
    entities,
    ownItemCounts,
    itemCounts,
    entityCounts,
}: Props) {
    const t = useTranslation();
    const { auth } = usePage<SharedProps>().props;
    const canDelete = auth.user?.permissions.includes('manage entity types') ?? false;
    const links = useEntityLinks(entityTypes, linkedEntities, linkedItems);
    const [editing, setEditing] = useState<(ValuesDialogTarget & { family: 'items' | 'entities' }) | null>(null);
    const [deleting, setDeleting] = useState<Entity | null>(null);
    const [deletingItem, setDeletingItem] = useState<ItemTarget | null>(null);
    const [history, setHistory] = useState<HistoryTarget | null>(null);
    const list = { href: `/entities/${entityType.slug}`, label: entityType.plural };
    const path = `${list.href}/${entity.id}`;
    const back = useWayBack(path, [list]);
    const titleValues = links.named(entityType.properties, entity.values);
    const name = itemTitle(entityType, titleValues, t);
    const properties = [entityType, ...itemTypes].flatMap(({ properties }) => properties);

    useDeletedRecords([entity.id], () => router.visit(back.href, { replace: true }));
    useDeletedRecords(
        // What uses the entity links to it: once it's deleted, only the way back is left.
        [
            ...(items?.data ?? entities?.data ?? []).map(({ id }) => id),
            ...Object.keys(linkedItems),
            ...Object.keys(linkedEntities),
        ].filter((id) => id !== entity.id),
        () => router.reload(),
    );

    return (
        <>
            <Head title={name} />
            <EntityHrefContext value={entityPages(entityTypes, properties, entity.id)}>
                <RecordPage
                    back={back}
                    image={
                        entityType.allows_image && (
                            <PageImage
                                image={entity.image && savedImage(`/entities/${entity.id}`, entity.image)}
                                name={name}
                            />
                        )
                    }
                    heading={
                        <CardHeading
                            place="page"
                            singular={entityType.singular}
                            header={entityType.header}
                            values={titleValues}
                        />
                    }
                    actions={
                        <>
                            <Button
                                variant="outline"
                                size="sm"
                                className="mr-1"
                                onClick={() => setEditing({ family: 'entities', type: entityType, record: entity })}
                            >
                                <PencilIcon />
                                {t('common.edit')}
                            </Button>
                            <HistoryButton
                                name={name}
                                onClick={() => setHistory({ path: `/entities/${entity.id}`, name })}
                            />
                            {canDelete && <DeleteButton onClick={() => setDeleting(entity)} />}
                        </>
                    }
                    record={entity}
                >
                    <EntityProperties
                        large
                        layout={entityType.layout?.list ?? entityType.properties.map(({ id }) => id)}
                        properties={entityType.properties.map((property) => ({ ...property, key: property.id }))}
                        name={name}
                        values={links.detailed(
                            entityType.properties,
                            entity.values,
                            entityType.layout?.fields,
                            `/entities/${entity.id}`,
                        )}
                        className="border-t pt-6"
                    />
                </RecordPage>
                <Uses
                    path={path}
                    entity={entity.id}
                    name={name}
                    itemCount={ownItemCounts[entity.id] ?? 0}
                    entityCount={Object.values(entityCounts[entity.id] ?? {}).reduce((sum, count) => sum + count, 0)}
                    showsItems={!!items}
                >
                    {items && (
                        <>
                            <ItemList
                                items={items.data}
                                itemTypes={itemTypes}
                                links={links}
                                onEdit={(target) => setEditing({ ...target, family: 'items' })}
                                onShowHistory={setHistory}
                                onDelete={setDeletingItem}
                            />
                            <Pagination paginator={items} preserveScroll={false} />
                        </>
                    )}
                    {entities && (
                        <>
                            {/* Each row is a link already. */}
                            <EntityHrefContext value={() => undefined}>
                                <LinkedEntityList entities={entities.data} entityTypes={entityTypes} links={links} />
                            </EntityHrefContext>
                            <Pagination paginator={entities} preserveScroll={false} />
                        </>
                    )}
                </Uses>
            </EntityHrefContext>
            <EntityLinksContext value={links}>
                {(['entities', 'items'] as const).map((family) => (
                    <ValuesDialog
                        key={family}
                        family={family}
                        target={editing?.family === family ? editing : null}
                        onOpenChange={(open) => !open && setEditing(null)}
                        onSaved={() => setEditing(null)}
                    />
                ))}
            </EntityLinksContext>
            <DeleteEntityDialog
                target={deleting}
                type={entityType}
                entityTypes={entityTypes}
                links={links}
                itemCounts={itemCounts}
                entityCounts={entityCounts}
                back={back.href}
                onClose={() => setDeleting(null)}
            />
            <DeleteItemDialog target={deletingItem} links={links} onClose={() => setDeletingItem(null)} />
            <HistoryDialog target={history} onClose={() => setHistory(null)} />
        </>
    );
}

/** What uses the entity: two tabs, or a title when there are only items or only entities, or nothing. */
function Uses({
    path,
    entity,
    name,
    itemCount,
    entityCount,
    showsItems,
    children,
}: {
    path: string;
    entity: string;
    name: string;
    itemCount: number;
    entityCount: number;
    showsItems: boolean;
    children: ReactNode;
}) {
    const t = useTranslation();
    if (itemCount + entityCount === 0) return null;
    const hasTabs = itemCount > 0 && entityCount > 0;

    return (
        <section className="mt-4 flex flex-col gap-4">
            <div
                className={cn(
                    'flex flex-col gap-x-6 gap-y-4 sm:flex-row sm:items-center sm:justify-between',
                    hasTabs && 'sm:border-b',
                )}
            >
                {hasTabs ? (
                    <nav aria-label={name} className="flex gap-5 overflow-x-auto border-b sm:-mb-px sm:border-b-0">
                        <TabLink
                            href={path}
                            label={t('entities.associated_items')}
                            count={itemCount}
                            current={showsItems}
                            preserveScroll
                            className="px-1"
                        />
                        <TabLink
                            href={`${path}?tab=entities`}
                            label={t('entities.linked_entities')}
                            count={entityCount}
                            current={!showsItems}
                            preserveScroll
                            className="px-1"
                        />
                    </nav>
                ) : (
                    <h2 className="flex items-baseline gap-2 font-semibold">
                        {t(showsItems ? 'entities.associated_items' : 'entities.linked_entities')}{' '}
                        <span className="text-muted-foreground text-sm font-normal">
                            {showsItems ? itemCount : entityCount}
                        </span>
                    </h2>
                )}
                {showsItems && (
                    <Link
                        href={`/?entity=${entity}`}
                        className="text-muted-foreground hover:text-foreground focus-visible:ring-ring/50 self-start rounded-sm text-sm underline underline-offset-4 outline-none focus-visible:ring-[3px] sm:self-auto"
                    >
                        {t('entities.view_in_collection')}
                    </Link>
                )}
            </div>
            {children}
        </section>
    );
}

Show.layout = appLayout;
