import { Head, router } from '@inertiajs/react';
import { useState } from 'react';

import { DeleteTypeDialog } from '@/components/types/delete-type-dialog';
import {
    EditHeaderDialog,
    EditLayoutDialog,
    EditNameDialog,
    EditPropertiesDialog,
} from '@/components/types/type-edit-dialogs';
import { type ManagedType, type TypeFamily, TypeFamilyProvider } from '@/components/types/type-family';
import { TypeGrid, TypesEmpty } from '@/components/types/type-list';
import { TypeWizard } from '@/components/types/type-wizard';
import AppLayout from '@/layouts/app-layout';
import { useTranslation } from '@/lib/i18n';

type Props = {
    family: TypeFamily;
    types: ManagedType[];
    /** How many items or entities have a value for each property, by property id; properties without any are left out. */
    valueCounts?: Record<string, number>;
};

/** The page of the item types, or of the entity types: their cards, and the dialogs that create and edit them. */
export function TypesPage({ family, types, valueCounts }: Props) {
    const t = useTranslation();
    const { path, texts } = family;
    // Dragging shows the new order at once, before the server has saved it.
    const [ordered, setOrdered] = useState(types);
    const [received, setReceived] = useState(types);
    const [creating, setCreating] = useState(false);
    const [renaming, setRenaming] = useState<ManagedType | null>(null);
    const [editingProperties, setEditingProperties] = useState<ManagedType | null>(null);
    const [editingHeader, setEditingHeader] = useState<ManagedType | null>(null);
    const [editingLayout, setEditingLayout] = useState<ManagedType | null>(null);
    const [deleting, setDeleting] = useState<ManagedType | null>(null);

    if (types !== received) {
        setReceived(types);
        setOrdered(types);
    }

    const reorder = (changed: ManagedType[]) => {
        setOrdered(changed);
        router.put(`${path}/order`, { ids: changed.map(({ id }) => id) }, { preserveScroll: true });
    };

    return (
        <TypeFamilyProvider value={family}>
            <AppLayout>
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
                        onEditLayout={setEditingLayout}
                        onDelete={setDeleting}
                    />
                )}
                <TypeWizard open={creating} onOpenChange={setCreating} onCreated={() => setCreating(false)} />
                <EditNameDialog
                    type={renaming}
                    onOpenChange={(open) => !open && setRenaming(null)}
                    onSaved={() => setRenaming(null)}
                />
                <EditPropertiesDialog
                    type={editingProperties}
                    valueCounts={valueCounts}
                    onOpenChange={(open) => !open && setEditingProperties(null)}
                    onSaved={() => setEditingProperties(null)}
                />
                <EditHeaderDialog
                    type={editingHeader}
                    onOpenChange={(open) => !open && setEditingHeader(null)}
                    onSaved={() => setEditingHeader(null)}
                />
                <EditLayoutDialog
                    type={editingLayout}
                    onOpenChange={(open) => !open && setEditingLayout(null)}
                    onSaved={() => setEditingLayout(null)}
                />
                <DeleteTypeDialog
                    type={deleting}
                    onOpenChange={(open) => !open && setDeleting(null)}
                    onConfirm={(type) => router.delete(`${path}/${type.id}`, { preserveScroll: true })}
                />
            </AppLayout>
        </TypeFamilyProvider>
    );
}
