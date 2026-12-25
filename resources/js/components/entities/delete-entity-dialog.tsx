import { router } from '@inertiajs/react';
import { useState } from 'react';

import { DeleteDialog } from '@/components/delete-dialog';
import { itemTitle, toastItem } from '@/components/items/item-title';
import { type Refusal, RefusalDialog } from '@/components/refusal-dialog';
import { rememberDeleted } from '@/hooks/use-deleted-records';
import type { EntityLinks } from '@/hooks/use-entity-links';
import { useTranslation } from '@/lib/i18n';
import { lowercaseName } from '@/lib/text';
import type { Entity, EntityType } from '@/types';

/** What uses each entity of a page, by entity id, for those who can delete them. */
export type EntityUses = {
    /** How many items, of every user. */
    itemCounts: Record<string, number>;
    /** How many other entities of each type, then by type id. */
    entityCounts: Record<string, Record<string, number>>;
};

/** Deletes `target`, an entity of `type`, once it's confirmed, or says what uses it, which keeps it from being deleted. */
export function DeleteEntityDialog({
    target,
    type,
    entityTypes,
    links,
    itemCounts,
    entityCounts,
    back,
    onClose,
}: EntityUses & {
    target: Entity | null;
    type: EntityType;
    entityTypes: EntityType[];
    links: EntityLinks;
    /** The list to go back to, from the page of the entity, whose place it takes in the history. */
    back?: string;
    onClose: () => void;
}) {
    const t = useTranslation();
    /** The one that the server refused to delete. */
    const [refused, setRefused] = useState<Entity | null>(null);
    const isUsed = !!target && (target.id in itemCounts || target.id in entityCounts);
    const undeletable = refused ?? (isUsed ? target : null);
    const titleValues = ({ values }: Entity) => links.named(type.properties, values);
    const nameOf = (entity: Entity) => itemTitle(type, titleValues(entity), t);

    const remove = (entity: Entity) =>
        router.delete(`/entities/${entity.id}`, {
            ...(back === undefined ? { preserveScroll: true } : { data: { back }, replace: true }),
            onSuccess: () => {
                rememberDeleted([entity.id]);
                toastItem('deleted', type, titleValues(entity), t);
            },
            // Something may have started to use it since the page loaded.
            onError: () => setRefused(entity),
        });

    /** “1 item uses it, in all collections. 2 publishers use it.” */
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
            title: t('entities.delete_refused_title', { name: nameOf(entity) }),
            description: sentences.length > 0 ? sentences.join(' ') : t('errors.entity_in_use'),
        };
    };

    return (
        <>
            <DeleteDialog
                target={isUsed ? null : target}
                title={(entity) => t('items.delete_title', { name: nameOf(entity) })}
                description={() => t('entities.delete_description')}
                onOpenChange={(open) => !open && onClose()}
                onConfirm={remove}
            />
            <RefusalDialog
                refusal={undeletable && refusalOf(undeletable)}
                onClose={() => {
                    setRefused(null);
                    onClose();
                }}
            />
        </>
    );
}
