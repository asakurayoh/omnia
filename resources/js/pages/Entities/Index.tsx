import { Head, router, usePage } from '@inertiajs/react';
import { LibraryIcon, PencilIcon, PlusIcon, Trash2Icon } from 'lucide-react';
import { useState } from 'react';

import { CardHeading } from '@/components/card-heading';
import { DeleteDialog } from '@/components/delete-dialog';
import { EmptyState } from '@/components/empty-state';
import { PropertyFilteredList } from '@/components/filters/property-filtered-list';
import { addText, emptyTitle, itemTitle, toastItem } from '@/components/items/item-title';
import { Pagination } from '@/components/pagination';
import { type Refusal, RefusalDialog } from '@/components/refusal-dialog';
import { Button } from '@/components/ui/button';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { ValuesDialog, type ValuesDialogTarget } from '@/components/values-dialog';
import { EntityLinksContext, useEntityLinks } from '@/hooks/use-entity-links';
import AppLayout from '@/layouts/app-layout';
import type { LinkedEntities } from '@/lib/entity-links';
import { useTranslation } from '@/lib/i18n';
import { lowercaseName } from '@/lib/text';
import type { AppliedFilters, Entity, EntityType, Paginator, SharedProps } from '@/types';

type Props = {
    /** With its properties and header. */
    entityType: EntityType;
    /** Every entity type, with its properties and header, for the links of the form. */
    entityTypes: EntityType[];
    /** In alphabetical order of their titles. */
    entities: Paginator<Entity>;
    /** Those that `entities` link to, by id. */
    linkedEntities: LinkedEntities;
    /** Those that `entities` match. */
    filters: AppliedFilters;
    /** How many items, of every user, use each entity of the page, by entity id, for those who can delete them. */
    itemCounts: Record<string, number>;
    /** How many other entities of each type use each entity of the page, by entity id then type id, the same way. */
    entityCounts: Record<string, Record<string, number>>;
};

export default function Entities({
    entityType,
    entityTypes,
    entities,
    linkedEntities,
    filters,
    itemCounts,
    entityCounts,
}: Props) {
    const t = useTranslation();
    const { auth } = usePage<SharedProps>().props;
    const canDelete = auth.user?.permissions.includes('manage entity types') ?? false;
    const [editing, setEditing] = useState<ValuesDialogTarget | null>(null);
    const [deleting, setDeleting] = useState<Entity | null>(null);
    const [undeletable, setUndeletable] = useState<Entity | null>(null);
    const { gender } = entityType;
    const links = useEntityLinks(entityTypes, linkedEntities);
    /** The values as titles show them. */
    const titleValues = ({ values }: Entity) => links.named(entityType.properties, values);

    const addButton = (
        <Button onClick={() => setEditing({ type: entityType })}>
            <PlusIcon />
            {addText(entityType, t)}
        </Button>
    );

    const remove = (entity: Entity) =>
        router.delete(`/entities/${entity.id}`, {
            preserveScroll: true,
            onSuccess: () => toastItem('deleted', entityType, titleValues(entity), t),
            // Something may have started to use it since the page loaded.
            onError: () => setUndeletable(entity),
        });

    const isUsed = ({ id }: Entity) => id in itemCounts || id in entityCounts;

    /** “1 item uses it. 2 publishers use it.” */
    const refusalOf = (entity: Entity): Refusal => {
        const items = itemCounts[entity.id];
        const byType = entityCounts[entity.id] ?? {};
        const sentences = [
            ...(items ? [t(`entities.used_${items === 1 ? 'one' : 'other'}`, { count: items })] : []),
            ...entityTypes.flatMap(({ id, singular, plural }) => {
                const count = byType[id];
                if (!count) return [];

                return count === 1
                    ? [t('entities.used_by_one', { count, name: lowercaseName(singular.trim()) })]
                    : [t('entities.used_by_other', { count, name: lowercaseName(plural.trim()) })];
            }),
        ];

        return {
            title: t('entities.delete_refused_title', { name: itemTitle(entityType, titleValues(entity), t) }),
            description: sentences.length > 0 ? sentences.join(' ') : t('errors.entity_in_use'),
        };
    };

    const heading = (
        <div className="flex flex-wrap items-end justify-between gap-4">
            <h1 className="min-w-0 text-2xl font-semibold break-words">{entityType.plural}</h1>
            {addButton}
        </div>
    );
    const list = (
        <>
            <Table>
                <TableHeader>
                    <TableRow>
                        <TableHead className="w-full whitespace-normal">{entityType.singular}</TableHead>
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
                                    inRow
                                    singular={entityType.singular}
                                    header={entityType.header}
                                    values={titleValues(entity)}
                                />
                            </TableCell>
                            <TableCell className="align-top">
                                <div className="flex items-center justify-end gap-1">
                                    <Button
                                        variant="ghost"
                                        size="sm"
                                        onClick={() => setEditing({ type: entityType, record: entity })}
                                    >
                                        <PencilIcon />
                                        {t('common.edit')}
                                    </Button>
                                    {canDelete && (
                                        <Button
                                            variant="ghost"
                                            size="icon"
                                            aria-label={t('common.delete')}
                                            onClick={() =>
                                                isUsed(entity) ? setUndeletable(entity) : setDeleting(entity)
                                            }
                                            className="text-muted-foreground hover:text-destructive size-8"
                                        >
                                            <Trash2Icon />
                                        </Button>
                                    )}
                                </div>
                            </TableCell>
                        </TableRow>
                    ))}
                </TableBody>
            </Table>
            <Pagination paginator={entities} preserveScroll={false} />
        </>
    );

    return (
        <AppLayout>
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
                    applied={filters}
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
                />
            </EntityLinksContext>
            <DeleteDialog
                target={deleting}
                title={(entity) => t('items.delete_title', { name: itemTitle(entityType, titleValues(entity), t) })}
                description={() => t('entities.delete_description')}
                onOpenChange={(open) => !open && setDeleting(null)}
                onConfirm={remove}
            />
            <RefusalDialog refusal={undeletable && refusalOf(undeletable)} onClose={() => setUndeletable(null)} />
        </AppLayout>
    );
}
