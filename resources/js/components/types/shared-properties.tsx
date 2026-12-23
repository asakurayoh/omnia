import { router } from '@inertiajs/react';
import { ListPlusIcon, PencilIcon, Trash2Icon } from 'lucide-react';
import { useState } from 'react';

import { DeleteDialog } from '@/components/delete-dialog';
import { type Refusal, RefusalDialog } from '@/components/refusal-dialog';
import { kindOf, PropertyDialog } from '@/components/types/property-dialog';
import { useTypeFamily } from '@/components/types/type-family';
import { Button } from '@/components/ui/button';
import { useTranslation } from '@/lib/i18n';
import { draftOfShared, typesUsing } from '@/lib/shared-properties';
import type { PropertyDraft, SharedProperty } from '@/types';

/** The section of the Item types page with the properties defined once, for any type to use. */
export function SharedProperties() {
    const t = useTranslation();
    const { sharing } = useTypeFamily();
    const [open, setOpen] = useState(false);
    const [editing, setEditing] = useState<PropertyDraft | null>(null);
    const [deleting, setDeleting] = useState<SharedProperty | null>(null);
    const [refused, setRefused] = useState<Refusal | null>(null);
    const properties = sharing?.properties ?? [];
    const namesUsing = ({ id }: SharedProperty) => typesUsing(sharing?.itemTypes ?? [], id).map(({ plural }) => plural);

    const edit = (property: SharedProperty | null) => {
        setEditing(property && draftOfShared(property));
        setOpen(true);
    };

    const refuse = (property: SharedProperty, description: string | undefined) =>
        setRefused({
            title: t('properties.delete_refused_title', { name: property.label }),
            description: description ?? t('errors.unexpected'),
        });

    const askToDelete = (property: SharedProperty) => {
        const names = namesUsing(property);
        if (names.length > 0) refuse(property, t('errors.shared_property_used', { names: t.list(names) }));
        else setDeleting(property);
    };

    const remove = (property: SharedProperty) =>
        router.delete(`/item-types/shared-properties/${property.id}`, {
            preserveScroll: true,
            // A type may use it since the page loaded.
            onError: (errors) => refuse(property, t.message(errors.shared_property)),
        });

    return (
        <section className="flex flex-col gap-4 pt-4" aria-labelledby="shared-properties">
            <div className="flex flex-col gap-1">
                <h2 id="shared-properties" className="text-lg font-semibold">
                    {t('shared_properties.title')}
                </h2>
                <p className="text-muted-foreground text-sm">{t('shared_properties.description')}</p>
            </div>
            {properties.length > 0 && (
                <ul className="divide-y rounded-xl border">
                    {properties.map((property) => (
                        <SharedPropertyRow
                            key={property.id}
                            property={property}
                            names={namesUsing(property)}
                            onEdit={() => edit(property)}
                            onDelete={() => askToDelete(property)}
                        />
                    ))}
                </ul>
            )}
            <Button variant="outline" className="self-start" onClick={() => edit(null)}>
                <ListPlusIcon />
                {t('shared_properties.new')}
            </Button>
            <PropertyDialog open={open} onOpenChange={setOpen} property={editing} />
            <DeleteDialog
                target={deleting}
                title={({ label }) => t('shared_properties.delete_title', { name: label })}
                description={() => t('shared_properties.delete_description')}
                onOpenChange={(open) => !open && setDeleting(null)}
                onConfirm={remove}
            />
            <RefusalDialog refusal={refused} onClose={() => setRefused(null)} />
        </section>
    );
}

function SharedPropertyRow({
    property,
    names,
    onEdit,
    onDelete,
}: {
    property: SharedProperty;
    names: string[];
    onEdit: () => void;
    onDelete: () => void;
}) {
    const t = useTranslation();
    const kind = kindOf(property.kind);

    return (
        <li className="bg-card flex items-center gap-2 py-2 pr-2 pl-4 first:rounded-t-xl last:rounded-b-xl">
            <div className="grid min-w-0 flex-1 gap-0.5 sm:grid-cols-[minmax(0,11rem)_minmax(0,1fr)_auto] sm:items-center sm:gap-3">
                <span className="truncate text-sm font-medium">{property.label}</span>
                <span className="text-muted-foreground text-xs wrap-break-word sm:text-sm">
                    {names.length > 0
                        ? t('shared_properties.used_by', { names: names.join(', ') })
                        : t('shared_properties.unused')}
                </span>
                <span className="text-muted-foreground flex items-center gap-1.5 text-xs sm:text-sm">
                    <kind.icon className="size-3.5 sm:size-4" />
                    {t(kind.label)}
                </span>
            </div>
            <Button variant="ghost" size="icon" aria-label={t('common.edit')} onClick={onEdit}>
                <PencilIcon />
            </Button>
            <Button
                variant="ghost"
                size="icon"
                aria-label={t('common.delete')}
                onClick={onDelete}
                className="text-muted-foreground hover:text-destructive"
            >
                <Trash2Icon />
            </Button>
        </li>
    );
}
