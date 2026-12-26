import { Head, router, usePage } from '@inertiajs/react';
import { LibraryIcon, PlusIcon } from 'lucide-react';
import { useState } from 'react';

import { HistoryDialog, type HistoryTarget } from '@/components/activity-log/history-dialog';
import { CardHeading } from '@/components/card-heading';
import { EmptyState } from '@/components/empty-state';
import { DeleteEntityDialog, type EntityUses } from '@/components/entities/delete-entity-dialog';
import { EntityActions } from '@/components/entities/entity-actions';
import { EntityHrefContext } from '@/components/entities/entity-link';
import { MergeDialog } from '@/components/entities/merge-dialog';
import { OwnItemCount } from '@/components/entities/own-item-count';
import { PropertyFilteredList } from '@/components/filters/property-filtered-list';
import { addText, emptyTitle, itemTitle } from '@/components/items/item-title';
import { Pagination } from '@/components/pagination';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { ValuesDialog, type ValuesDialogTarget } from '@/components/values-dialog';
import { useDeletedRecords } from '@/hooks/use-deleted-records';
import { EntityLinksContext, useEntityLinks } from '@/hooks/use-entity-links';
import { appLayout } from '@/layouts/page-layouts';
import { entityPage, entityPages, type LinkedEntities } from '@/lib/entity-links';
import { useTranslation } from '@/lib/i18n';
import { lowercaseName } from '@/lib/text';
import type { AppliedFilters, Entity, EntityType, ListSort, ListViews, Paginator, SharedProps } from '@/types';

type Props = EntityUses & {
    /** With its properties and header. */
    entityType: EntityType;
    /** Every entity type, with its properties and header, for the links of the form. */
    entityTypes: EntityType[];
    /** In the order of `sort`. */
    entities: Paginator<Entity>;
    /** Those that `entities` link to, by id. */
    linkedEntities: LinkedEntities;
    /** Those that `entities` match. */
    filters: AppliedFilters;
    sort: ListSort;
    /** The user's views of the list. */
    views: ListViews;
    /** How many of the user's own items use each entity of the page, by entity id, without those at 0. */
    ownItemCounts: Record<string, number>;
};

export default function Entities({
    entityType,
    entityTypes,
    entities,
    linkedEntities,
    filters,
    sort,
    views,
    ownItemCounts,
    itemCounts,
    entityCounts,
}: Props) {
    const t = useTranslation();
    const { auth } = usePage<SharedProps>().props;
    const canDelete = auth.user?.permissions.includes('manage entity types') ?? false;
    const [editing, setEditing] = useState<ValuesDialogTarget | null>(null);
    const [deleting, setDeleting] = useState<Entity | null>(null);
    const [merging, setMerging] = useState<Entity | null>(null);
    const [history, setHistory] = useState<HistoryTarget | null>(null);
    const { gender } = entityType;
    const links = useEntityLinks(entityTypes, linkedEntities);
    /** The values as titles show them. */
    const titleValues = ({ values }: Entity) => links.named(entityType.properties, values);
    const nameOf = (entity: Entity) => itemTitle(entityType, titleValues(entity), t);
    useDeletedRecords([...entities.data.map(({ id }) => id), ...Object.keys(linkedEntities)], () => router.reload());

    const addButton = (
        <Button onClick={() => setEditing({ type: entityType })}>
            <PlusIcon />
            {addText(entityType, t)}
        </Button>
    );

    const heading = (
        <div className="flex flex-wrap items-end justify-between gap-4">
            <h1 className="min-w-0 text-2xl font-semibold break-words">{entityType.plural}</h1>
            {addButton}
        </div>
    );
    const list = (
        <EntityHrefContext value={entityPages(entityTypes, entityType.properties)}>
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead className="w-full whitespace-normal">{entityType.singular}</TableHead>
                        <TableHead className="pr-4 text-right sm:pr-10">{t('entities.items')}</TableHead>
                        <TableHead>
                            <span className="sr-only">{t('common.actions')}</span>
                        </TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    {entities.data.map((entity) => (
                        <TableRow key={entity.id}>
                            <TableCell className="align-top whitespace-normal">
                                <CardHeading
                                    place="row"
                                    singular={entityType.singular}
                                    header={entityType.header}
                                    values={titleValues(entity)}
                                    href={entityPage(entityType, entity.id)}
                                />
                            </TableCell>
                            <TableCell className="pr-4 text-right align-top sm:pr-10">
                                <OwnItemCount
                                    href={entityPage(entityType, entity.id) ?? `/?entity=${entity.id}`}
                                    name={nameOf(entity)}
                                    count={ownItemCounts[entity.id] ?? 0}
                                />
                            </TableCell>
                            <TableCell className="align-top">
                                <EntityActions
                                    name={nameOf(entity)}
                                    onEdit={() => setEditing({ type: entityType, record: entity })}
                                    onCopy={() => setEditing({ type: entityType, original: entity })}
                                    onMerge={canDelete ? () => setMerging(entity) : undefined}
                                    onShowHistory={() =>
                                        setHistory({
                                            path: `/entities/${entity.id}`,
                                            name: nameOf(entity),
                                        })
                                    }
                                    onDelete={canDelete ? () => setDeleting(entity) : undefined}
                                />
                            </TableCell>
                        </TableRow>
                    ))}
                </TableBody>
            </Table>
            <Pagination paginator={entities} preserveScroll={false} />
        </EntityHrefContext>
    );

    return (
        <>
            <Head title={entityType.plural} />
            {entities.total === 0 && Object.keys(filters).length === 0 ? (
                <>
                    <h1 className="text-2xl font-semibold break-words">{entityType.plural}</h1>
                    <EmptyState
                        icon={LibraryIcon}
                        title={emptyTitle(entityType, t)}
                        description={t(`entities.empty_description_${gender}`, {
                            Plural: entityType.plural.trim(),
                            plural: lowercaseName(entityType.plural.trim()),
                        })}
                    >
                        {addButton}
                    </EmptyState>
                </>
            ) : (
                <PropertyFilteredList
                    type={entityType}
                    links={links}
                    list={{ entity_type_id: entityType.id }}
                    applied={filters}
                    sort={sort}
                    views={views}
                    total={entities.total}
                    heading={heading}
                >
                    {list}
                </PropertyFilteredList>
            )}
            <EntityLinksContext value={links}>
                <ValuesDialog
                    family="entities"
                    target={editing}
                    onOpenChange={(open) => !open && setEditing(null)}
                    onSaved={() => setEditing(null)}
                    onAddNext={setEditing}
                />
                <MergeDialog
                    entity={merging}
                    type={entityType}
                    entityTypes={entityTypes}
                    onClose={() => setMerging(null)}
                />
            </EntityLinksContext>
            <DeleteEntityDialog
                target={deleting}
                type={entityType}
                entityTypes={entityTypes}
                links={links}
                itemCounts={itemCounts}
                entityCounts={entityCounts}
                onClose={() => setDeleting(null)}
            />
            <HistoryDialog target={history} onClose={() => setHistory(null)} />
        </>
    );
}

Entities.layout = appLayout;
