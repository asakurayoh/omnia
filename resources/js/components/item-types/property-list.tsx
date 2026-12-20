import { DragDropProvider } from '@dnd-kit/react';
import { useSortable } from '@dnd-kit/react/sortable';
import { InfoIcon, ListPlusIcon, PencilIcon, PlusIcon, Trash2Icon, TriangleAlertIcon } from 'lucide-react';
import { useState } from 'react';

import { DragHandle } from '@/components/item-types/drag-handle';
import { kindOf, PropertyDialog } from '@/components/item-types/property-dialog';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { FieldError } from '@/components/ui/field';
import { type Translate, useTranslation } from '@/lib/i18n';
import {
    fitsHeader,
    templatesMergedWithout,
    templatesTitledOnlyBy,
    templatesUsing,
    propertiesLeavingHeader,
} from '@/lib/item-header';
import { reorder } from '@/lib/reorder';
import { lowercaseName } from '@/lib/text';
import { cn } from '@/lib/utils';
import type { ItemType, Property, PropertyDraft } from '@/types';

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

/** “templates 1, 2 and 3”, with the key ending in `_one` or `_other`. */
function templateNumbers(indices: number[], t: Translate): { count: 'one' | 'other'; templates: string } {
    return {
        count: indices.length === 1 ? 'one' : 'other',
        templates: t.list(indices.map((index) => String(index + 1))),
    };
}

type Props = {
    properties: PropertyDraft[];
    onChange: (properties: PropertyDraft[]) => void;
    /** A message from the server, or a translation key. */
    error?: string;
    /**
     * The type as saved, when editing it. Its header refuses a deletion or a kind change that would leave a template
     * without a title, and the list tells which templates its changes will touch.
     */
    saved?: ItemType;
    /** How many items have a value for each saved property, by id: those can't be deleted nor change kind. */
    itemCounts?: Record<string, number>;
};

/** Step 2 of the item type wizard: its properties, added in a dialog and reordered by dragging. */
export function PropertyList({ properties, onChange, error, saved, itemCounts = {} }: Props) {
    const t = useTranslation();
    const [open, setOpen] = useState(false);
    const [editing, setEditing] = useState<PropertyDraft | null>(null);
    const [refused, setRefused] = useState<{ key: string; message: string } | null>(null);
    const templates = saved?.header.templates ?? [];
    const removed = saved ? propertiesLeavingHeader(templates, properties) : new Set<string>();

    /** The templates whose whole title would be gone once this property is removed too. */
    const emptiedBy = (key: string) => templatesTitledOnlyBy(templates, new Set([...removed, key]));

    /** Why items keep the property as it is, with `key` ending in `_one` or `_other`, if any has a value for it. */
    const usedBy = (property: PropertyDraft, key: 'delete_used' | 'kind_used'): string | undefined => {
        const count = (property.id && itemCounts[property.id]) || 0;
        if (!saved || count === 0) return;

        return t(`properties.${key}_${count === 1 ? 'one' : 'other'}`, {
            name: property.label,
            count,
            items: lowercaseName(count === 1 ? saved.singular : saved.plural),
        });
    };

    const change = (changed: PropertyDraft[]) => {
        setRefused(null);
        onChange(changed);
    };

    const remove = (property: PropertyDraft) => {
        const used = usedBy(property, 'delete_used');
        if (used) {
            setRefused({ key: property.key, message: used });
            return;
        }

        const emptied = emptiedBy(property.key);
        if (emptied.length === 0) {
            change(properties.filter(({ key }) => key !== property.key));
            return;
        }

        const { count, templates: numbers } = templateNumbers(emptied, t);
        setRefused({
            key: property.key,
            message: t(`properties.delete_refused_${count}`, { name: property.label, templates: numbers }),
        });
    };

    const refuseKind = (property: PropertyDraft): string | undefined => {
        const savedKind = saved?.properties.find(({ id }) => id === property.id)?.kind;
        if (savedKind && savedKind !== property.kind) {
            const used = usedBy(property, 'kind_used');
            if (used) return used;
        }

        if (fitsHeader(property.kind)) return;

        const emptied = emptiedBy(property.key);
        if (emptied.length === 0) return;

        const { count, templates: numbers } = templateNumbers(emptied, t);

        return t(`properties.kind_refused_${count}`, {
            name: property.label,
            kind: t(kindOf(property.kind).label),
            templates: numbers,
        });
    };

    const notices = (saved?.properties ?? []).flatMap((property) => {
        const using = removed.has(property.id) ? templatesUsing(templates, property.id) : [];
        if (using.length === 0) return [];

        const { count, templates: numbers } = templateNumbers(using, t);

        return [t(`properties.header_notice_${count}`, { name: property.label, templates: numbers })];
    });
    const merged = removed.size > 0 ? templatesMergedWithout(templates, removed) : [];
    if (merged.length > 0) {
        const { count, templates: numbers } = templateNumbers(merged, t);
        notices.push(t(`properties.header_merge_${count}`, { templates: numbers }));
    }

    const edit = (property: PropertyDraft | null) => {
        setEditing(property);
        setOpen(true);
    };

    const save = (property: PropertyDraft) => {
        change(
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
                            if (!event.canceled) change(reorder(properties, ({ key }) => key, event));
                        }}
                    >
                        <ul className="divide-y rounded-xl border">
                            {properties.map((property, index) => (
                                <PropertyRow
                                    key={property.key}
                                    property={property}
                                    index={index}
                                    sortable={properties.length > 1}
                                    refused={refused?.key === property.key}
                                    onEdit={() => edit(property)}
                                    onDelete={() => remove(property)}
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
            {refused && (
                <Alert variant="destructive">
                    <TriangleAlertIcon />
                    <AlertDescription>{refused.message}</AlertDescription>
                </Alert>
            )}
            {notices.length > 0 && (
                <Alert>
                    <InfoIcon />
                    <AlertDescription>
                        {notices.map((notice) => (
                            <p key={notice}>{notice}</p>
                        ))}
                    </AlertDescription>
                </Alert>
            )}
            <FieldError>{t.message(error)}</FieldError>
            <PropertyDialog
                open={open}
                onOpenChange={setOpen}
                property={editing}
                takenSlugs={properties.filter(({ key }) => key !== editing?.key).map(({ slug }) => slug)}
                refuse={saved ? refuseKind : undefined}
                onSubmit={save}
            />
        </div>
    );
}

function PropertyRow({
    property,
    index,
    sortable,
    refused,
    onEdit,
    onDelete,
}: {
    property: PropertyDraft;
    index: number;
    sortable: boolean;
    /** Its deletion was just refused. */
    refused: boolean;
    onEdit: () => void;
    onDelete: () => void;
}) {
    const t = useTranslation();
    const { ref, handleRef, isDragging } = useSortable({ id: property.key, index, disabled: !sortable });
    const kind = kindOf(property.kind);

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
                className={cn(
                    'text-muted-foreground hover:text-destructive',
                    refused && 'bg-destructive/10 text-destructive hover:bg-destructive/15',
                )}
            >
                <Trash2Icon />
            </Button>
        </li>
    );
}
