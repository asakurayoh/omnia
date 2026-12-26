import { Head, router } from '@inertiajs/react';
import { type ReactNode, useState } from 'react';

import { type Refusal, RefusalDialog } from '@/components/refusal-dialog';
import { DeleteTypeDialog } from '@/components/types/delete-type-dialog';
import {
    EditHeaderDialog,
    EditLayoutDialog,
    EditNameDialog,
    EditPropertiesDialog,
    EditSortTitleDialog,
} from '@/components/types/type-edit-dialogs';
import { type ManagedType, type TypeFamily, TypeFamilyProvider } from '@/components/types/type-family';
import { TypeGrid, TypesEmpty } from '@/components/types/type-list';
import { TypeWizard } from '@/components/types/type-wizard';
import { useTranslation } from '@/lib/i18n';

type Props = {
    family: TypeFamily;
    types: ManagedType[];
    /** How many items or entities have a value for each property, by property id; properties without any are left out. */
    valueCounts?: Record<string, number>;
    /** The names of the item types that link to each entity type, by its id: it can't be deleted. */
    linkedItemTypes?: Record<string, string[]>;
    /** The names of the other entity types that link to each one, the same way. */
    linkedEntityTypes?: Record<string, string[]>;
    /** Why each item type can't be deleted, by its id; those that can be are left out. */
    refusals?: Record<string, string>;
    /** How many entities of each entity type have an image, by its id; types without any are left out. */
    imageCounts?: Record<string, number>;
    /** What the page has under the types. */
    children?: ReactNode;
};

/** The page of the item types, or of the entity types: their cards, and the dialogs that create and edit them. */
export function TypesPage({
    family,
    types,
    valueCounts,
    linkedItemTypes = {},
    linkedEntityTypes = {},
    refusals = {},
    imageCounts = {},
    children,
}: Props) {
    const t = useTranslation();
    const { path, texts } = family;
    // Dragging shows the new order at once, before the server has saved it.
    const [ordered, setOrdered] = useState(types);
    const [received, setReceived] = useState(types);
    const [creating, setCreating] = useState(false);
    const [renaming, setRenaming] = useState<ManagedType | null>(null);
    const [editingProperties, setEditingProperties] = useState<ManagedType | null>(null);
    const [editingHeader, setEditingHeader] = useState<ManagedType | null>(null);
    const [editingSortTitle, setEditingSortTitle] = useState<ManagedType | null>(null);
    const [editingLayout, setEditingLayout] = useState<ManagedType | null>(null);
    const [deleting, setDeleting] = useState<ManagedType | null>(null);
    const [undeletable, setUndeletable] = useState<{ type: ManagedType; error?: string } | null>(null);

    if (types !== received) {
        setReceived(types);
        setOrdered(types);
    }

    // A shared property that changes while the dialog is open changes the type too.
    const editedProperties = types.find(({ id }) => id === editingProperties?.id) ?? editingProperties;

    const isLinked = ({ id }: ManagedType) =>
        !!(refusals[id] || linkedItemTypes[id]?.length || linkedEntityTypes[id]?.length);

    const refusalOf = ({ type: { id, plural }, error }: NonNullable<typeof undeletable>): Refusal => {
        const sentences = (
            [
                ['entity_types.used', linkedItemTypes[id]],
                ['entity_types.used_by_entity_types', linkedEntityTypes[id]],
            ] as const
        ).flatMap(([key, names = []]) =>
            names.length > 0 ? [t(`${key}_${names.length === 1 ? 'one' : 'other'}`, { names: t.list(names) })] : [],
        );

        return {
            title: t(`${texts}.delete_refused_title`, { name: plural }),
            description:
                sentences.length > 0
                    ? sentences.join(' ')
                    : (t.message(error) ?? refusals[id] ?? t('errors.entity_type_in_use')),
        };
    };

    const remove = (type: ManagedType) =>
        router.delete(`${path}/${type.id}`, {
            preserveScroll: true,
            // Another type may have linked to it since the page loaded, or a shared property links to it.
            onError: (errors) => setUndeletable({ type, error: errors.entity_type ?? errors.item_type }),
        });

    const reorder = (changed: ManagedType[]) => {
        setOrdered(changed);
        router.put(`${path}/order`, { ids: changed.map(({ id }) => id) }, { preserveScroll: true });
    };

    return (
        <TypeFamilyProvider value={family}>
            <Head title={t(`${texts}.title`)} />
            <div className="flex flex-wrap items-end justify-between gap-4">
                <div className="flex flex-col gap-1">
                    <h1 className="text-2xl font-semibold">{t(`${texts}.title`)}</h1>
                    <p className="text-muted-foreground">{t(`${texts}.description`)}</p>
                </div>
            </div>
            {ordered.length === 0 ? (
                <TypesEmpty onCreate={() => setCreating(true)} />
            ) : (
                <TypeGrid
                    types={ordered}
                    onReorder={reorder}
                    onCreate={() => setCreating(true)}
                    onEdit={setRenaming}
                    onEditProperties={setEditingProperties}
                    onEditHeader={setEditingHeader}
                    onEditSortTitle={setEditingSortTitle}
                    onEditLayout={setEditingLayout}
                    onDelete={(type) => (isLinked(type) ? setUndeletable({ type }) : setDeleting(type))}
                />
            )}
            {children}
            <TypeWizard open={creating} onOpenChange={setCreating} onCreated={() => setCreating(false)} />
            <EditNameDialog
                type={renaming}
                imageCount={renaming ? imageCounts[renaming.id] : undefined}
                onOpenChange={(open) => !open && setRenaming(null)}
                onSaved={() => setRenaming(null)}
            />
            <EditPropertiesDialog
                type={editedProperties}
                valueCounts={valueCounts}
                onOpenChange={(open) => !open && setEditingProperties(null)}
                onSaved={() => setEditingProperties(null)}
            />
            <EditHeaderDialog
                type={editingHeader}
                onOpenChange={(open) => !open && setEditingHeader(null)}
                onSaved={() => setEditingHeader(null)}
            />
            <EditSortTitleDialog
                type={editingSortTitle}
                onOpenChange={(open) => !open && setEditingSortTitle(null)}
                onSaved={() => setEditingSortTitle(null)}
            />
            <EditLayoutDialog
                type={editingLayout}
                onOpenChange={(open) => !open && setEditingLayout(null)}
                onSaved={() => setEditingLayout(null)}
            />
            <DeleteTypeDialog type={deleting} onOpenChange={(open) => !open && setDeleting(null)} onConfirm={remove} />
            <RefusalDialog refusal={undeletable && refusalOf(undeletable)} onClose={() => setUndeletable(null)} />
        </TypeFamilyProvider>
    );
}
