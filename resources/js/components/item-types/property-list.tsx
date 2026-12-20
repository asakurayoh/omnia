import { move } from '@dnd-kit/helpers';
import { DragDropProvider } from '@dnd-kit/react';
import { useSortable } from '@dnd-kit/react/sortable';
import { ListPlusIcon, PencilIcon, PlusIcon, Trash2Icon } from 'lucide-react';
import { useState } from 'react';

import { DragHandle } from '@/components/item-types/drag-handle';
import { PropertyDialog, propertyKinds } from '@/components/item-types/property-dialog';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { FieldError } from '@/components/ui/field';
import { useTranslation } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { Property, PropertyDraft } from '@/types';

/** The properties of a type, ready to edit in a form. */
export function propertyDrafts(properties: Property[]): PropertyDraft[] {
    return properties.map((property) => ({ ...property, key: property.id }));
}

/** The properties as the server expects them, without the keys of their rows. */
export function propertyFields(drafts: PropertyDraft[]): Omit<PropertyDraft, 'key'>[] {
    return drafts.map(({ key: _key, ...fields }) => fields);
}

/** The error to show under the list: about the list itself, or about the first property the server refused. */
export function propertiesError(errors: Record<string, string | undefined>): string | undefined {
    return errors.properties ?? Object.entries(errors).find(([field]) => field.startsWith('properties.'))?.[1];
}

type Props = {
    properties: PropertyDraft[];
    onChange: (properties: PropertyDraft[]) => void;
    /** A message from the server, or a translation key. */
    error?: string;
};

/** Step 2 of the item type wizard: its properties, added in a dialog and reordered by dragging. */
export function PropertyList({ properties, onChange, error }: Props) {
    const t = useTranslation();
    const [open, setOpen] = useState(false);
    const [editing, setEditing] = useState<PropertyDraft | null>(null);

    const edit = (property: PropertyDraft | null) => {
        setEditing(property);
        setOpen(true);
    };

    const save = (property: PropertyDraft) => {
        onChange(
            properties.some(({ key }) => key === property.key)
                ? properties.map((existing) => (existing.key === property.key ? property : existing))
                : [...properties, property],
        );
    };

    return (
        <div className="flex flex-col gap-3">
            {properties.length === 0 ? (
                <div className="flex flex-col items-center gap-3 px-6 py-10 text-center">
                    <span className="bg-muted text-muted-foreground flex size-10 items-center justify-center rounded-full">
                        <ListPlusIcon className="size-5" />
                    </span>
                    <div className="flex flex-col gap-1">
                        <p className="font-medium">{t('properties.empty_title')}</p>
                        <p className="text-muted-foreground max-w-sm text-sm">{t('properties.empty_description')}</p>
                    </div>
                    <Button type="button" onClick={() => edit(null)}>
                        <PlusIcon />
                        {t('properties.add')}
                    </Button>
                </div>
            ) : (
                <>
                    <DragDropProvider
                        onDragEnd={(event) => {
                            if (event.canceled) return;
                            const keys = move(
                                properties.map(({ key }) => key),
                                event,
                            );
                            onChange(keys.flatMap((key) => properties.filter((property) => property.key === key)));
                        }}
                    >
                        <ul className="divide-y rounded-xl border">
                            {properties.map((property, index) => (
                                <PropertyRow
                                    key={property.key}
                                    property={property}
                                    index={index}
                                    sortable={properties.length > 1}
                                    onEdit={() => edit(property)}
                                    onDelete={() => onChange(properties.filter(({ key }) => key !== property.key))}
                                />
                            ))}
                        </ul>
                    </DragDropProvider>
                    <Button type="button" variant="outline" className="self-start" onClick={() => edit(null)}>
                        <PlusIcon />
                        {t('properties.add')}
                    </Button>
                </>
            )}
            <FieldError>{t.message(error)}</FieldError>
            <PropertyDialog
                open={open}
                onOpenChange={setOpen}
                property={editing}
                takenSlugs={properties.filter(({ key }) => key !== editing?.key).map(({ slug }) => slug)}
                onSubmit={save}
            />
        </div>
    );
}

function PropertyRow({
    property,
    index,
    sortable,
    onEdit,
    onDelete,
}: {
    property: PropertyDraft;
    index: number;
    sortable: boolean;
    onEdit: () => void;
    onDelete: () => void;
}) {
    const t = useTranslation();
    const { ref, handleRef, isDragging } = useSortable({ id: property.key, index, disabled: !sortable });
    const kind = propertyKinds.find(({ kind }) => kind === property.kind) ?? propertyKinds[0];

    return (
        <li
            ref={ref}
            className={cn(
                'bg-card flex items-center gap-2 py-2 pr-2 pl-1 first:rounded-t-xl last:rounded-b-xl',
                isDragging && 'relative z-10 rounded-xl shadow-lg ring-1 ring-border',
            )}
        >
            <DragHandle ref={handleRef} disabled={!sortable} />
            <div className="flex min-w-0 flex-1 flex-col gap-0.5 sm:flex-row sm:items-center sm:gap-3">
                <span className="flex min-w-0 flex-1 items-center gap-2">
                    <span className="truncate text-sm font-medium">{property.label}</span>
                    {property.required && <Badge variant="secondary">{t('properties.required')}</Badge>}
                </span>
                <span className="text-muted-foreground flex items-center gap-1.5 text-xs sm:text-sm">
                    <kind.icon className="size-3.5 sm:size-4" />
                    {t(kind.label)}
                </span>
            </div>
            <Button type="button" variant="ghost" size="icon" aria-label={t('common.edit')} onClick={onEdit}>
                <PencilIcon />
            </Button>
            <Button
                type="button"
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
