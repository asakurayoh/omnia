import { DragDropProvider } from '@dnd-kit/react';
import { useSortable } from '@dnd-kit/react/sortable';
import { ChevronDownIcon, InfoIcon, ListPlusIcon, PencilIcon, PlusIcon, Share2Icon, Trash2Icon } from 'lucide-react';
import { useState } from 'react';

import { type ManagedType, useTypeFamily } from '@/components/types/type-family';
import { DragHandle } from '@/components/types/drag-handle';
import { precisionRefusal } from '@/components/types/precision-refusal';
import { kindOf, PropertyDialog } from '@/components/types/property-dialog';
import { ruleText } from '@/components/types/rule-sentence';
import { TypeRules } from '@/components/types/type-rules';
import { type Refusal, RefusalDialog } from '@/components/refusal-dialog';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { FieldError } from '@/components/ui/field';
import { useEscapeCancelsDrag } from '@/hooks/use-escape-cancels-drag';
import { isOne, type Translate, useTranslation } from '@/lib/i18n';
import { fieldChoices } from '@/lib/entity-fields';
import {
    entriesOf,
    fitsHeader,
    keepFields,
    templatesMergedWithout,
    templatesTitledOnlyBy,
    templatesUsing,
    propertiesLeavingHeader,
    withoutGoneFields,
    withOwnType,
} from '@/lib/item-header';
import { fitsArea } from '@/lib/item-layout';
import { typesLeftOut } from '@/lib/item-links';
import { propertiesErrors } from '@/lib/property-errors';
import { reorder } from '@/lib/reorder';
import { addableShared, draftOfShared, sharedPartOf } from '@/lib/shared-properties';
import { propertiesLeavingSortTitle } from '@/lib/sort-title';
import { lowercaseName } from '@/lib/text';
import { keptRules, lostRules, type RuleDraft, rulesWithout, withChangedRules } from '@/lib/type-rules';
import { cn } from '@/lib/utils';
import type { HeaderTemplate, Property, PropertyDraft, SharedProperty } from '@/types';

/** The properties of a type, ready to edit in a form. */
export function propertyDrafts(properties: Property[]): PropertyDraft[] {
    return properties.map((property) => ({ ...property, key: property.id }));
}

/** The properties as the server expects them: only what belongs to the type for a shared one. */
export function propertyFields(drafts: PropertyDraft[]): object[] {
    return drafts.map((draft) => {
        const { id, required, shared_property_id, share } = draft;
        if (shared_property_id) return { id, shared_property_id, required };

        return { id, required, ...sharedPartOf(draft), ...(share ? { share } : {}) };
    });
}

/** “templates 1, 2 and 3”, with the key ending in `_one` or `_other`. */
function templateNumbers(indices: number[], t: Translate): { count: 'one' | 'other'; templates: string } {
    return {
        count: indices.length === 1 ? 'one' : 'other',
        templates: t.list(indices.map((index) => String(index + 1))),
    };
}

/** How many fields the templates show of the entities of a property. */
function fieldsOf(templates: HeaderTemplate[], property: string): number {
    return templates
        .flatMap(entriesOf)
        .filter((entry) => entry.property === property)
        .reduce((count, { fields }) => count + fields.length, 0);
}

type Props = {
    /** The plural name of the type, as typed so far in the wizard. */
    typeName: string;
    properties: PropertyDraft[];
    /** What they require of each other, by their keys: some may name properties that are gone or no longer fit. */
    rules: RuleDraft[];
    /** With both, since a property that goes can take rules with it. */
    onChange: (properties: PropertyDraft[], rules: RuleDraft[]) => void;
    /** The errors of the form, from the server or translation keys: a refusal opens a dialog, the rest shows under the list. */
    errors: Record<string, string | undefined>;
    /** Clears the errors once the user has closed the dialog of a refusal from the server. */
    onRefusalSeen: () => void;
    /**
     * The type as saved, when editing it. Its header refuses a deletion or a kind change that would leave a template
     * without a title, and the list tells which templates its changes will touch.
     */
    saved?: ManagedType;
    /** How many items or entities have a value for each saved property, by id: those can't be deleted nor change kind. */
    valueCounts?: Record<string, number>;
};

/** Step 2 of the wizard: the properties of the type, added in a dialog and reordered by dragging. */
export function PropertyList({
    typeName,
    properties,
    rules,
    onChange,
    errors,
    onRefusalSeen,
    saved,
    valueCounts = {},
}: Props) {
    const t = useTranslation();
    const { texts, links, sharing } = useTypeFamily();
    const [open, setOpen] = useState(false);
    const [editing, setEditing] = useState<PropertyDraft | null>(null);
    const [refused, setRefused] = useState<Refusal | null>(null);
    const [dragging, setDragging] = useState(false);
    useEscapeCancelsDrag(dragging);
    const { error, refusal: serverRefusal } = propertiesErrors(errors);
    const templates = saved?.header.templates ?? [];
    const removed = saved ? propertiesLeavingHeader(templates, withOwnType(properties, saved.id)) : new Set<string>();

    /** The rules that saving keeps, as the list of the rules shows them. */
    const kept = keptRules(rules, properties);
    const change = (changed: PropertyDraft[]) => {
        // Saving takes what is saved out of the rules, and the list says so first. What was never saved leaves at once.
        const isLeaving = ({ key, id }: PropertyDraft) => !(saved && id) && !changed.some((other) => other.key === key);
        const gone = new Set(properties.filter(isLeaving).map(({ key }) => key));
        onChange(changed, saved ? rulesWithout(rules, gone) : keptRules(rules, changed));
    };

    /** The templates whose whole title would be gone once this property is removed too. */
    const emptiedBy = (key: string) => templatesTitledOnlyBy(templates, new Set([...removed, key]));

    const countSentence = (
        key: 'properties.used' | 'properties.multiple_used',
        counts: Record<string, number>,
        property: PropertyDraft,
    ): string | undefined => {
        const count = (property.id && counts[property.id]) || 0;
        if (!saved || count === 0) return;

        return t(`${key}_${count === 1 ? 'one' : 'other'}`, {
            count,
            items: lowercaseName(count === 1 ? saved.singular : saved.plural),
        });
    };

    /** How many items or entities have a value for the property, if any does: they keep it as it is. */
    const usedBy = (property: PropertyDraft) => countSentence('properties.used', valueCounts, property);

    /** How many items or entities have several others for the property, if any does. */
    const severalIn = (property: PropertyDraft) =>
        countSentence('properties.multiple_used', links?.severalValuesCounts ?? {}, property);

    /** The templates whose whole title the property is, if removing it would leave any without a title. */
    const wholeTitleOf = (property: PropertyDraft): string | undefined => {
        const emptied = emptiedBy(property.key);
        if (emptied.length === 0) return;

        const { count, templates: numbers } = templateNumbers(emptied, t);

        return t(`properties.whole_title_${count}`, { templates: numbers });
    };

    const remove = (property: PropertyDraft) => {
        // A gallery goes with its images, once saving asked.
        const isGallery = saved?.properties.find(({ id }) => id === property.id)?.kind === 'gallery';
        const why = (isGallery ? undefined : usedBy(property)) ?? wholeTitleOf(property);
        if (why) {
            setRefused({ title: t('properties.delete_refused_title', { name: property.label }), description: why });
            return;
        }

        change(properties.filter(({ key }) => key !== property.key));
    };

    const refuse = (property: PropertyDraft): Refusal | undefined => {
        const before = saved?.properties.find(({ id }) => id === property.id);
        const used = before && usedBy(property);
        if (used && before.kind !== property.kind) {
            return { title: t('properties.kind_used_title', { name: property.label }), description: used };
        }
        if (used && before.entity_type_id !== property.entity_type_id) {
            return { title: t('properties.entity_type_used_title', { name: property.label }), description: used };
        }
        if (used && !!before.two_way !== !!property.two_way) {
            return { title: t('properties.two_way_used_title', { name: property.label }), description: used };
        }
        if (used && !!before.other_label !== !!property.other_label) {
            return { title: t('properties.other_label_used_title', { name: property.label }), description: used };
        }
        const linkedTypes = links?.linkedTypeCounts?.[property.id ?? ''] ?? {};
        const leftOut = typesLeftOut(before?.linked_item_types, property.linked_item_types, Object.keys(linkedTypes));
        if (leftOut.length > 0) {
            const count = leftOut.reduce((sum, type) => sum + linkedTypes[type], 0);

            return {
                title: t('properties.linked_types_used_title', { name: property.label }),
                description: t(`properties.linked_types_used_${isOne(count, t) ? 'one' : 'other'}`, { count }),
            };
        }
        const several = before && !property.multiple && severalIn(property);
        if (several) {
            return { title: t('properties.multiple_used_title', { name: property.label }), description: several };
        }

        const precision =
            saved &&
            before &&
            precisionRefusal(
                property,
                links?.dateUses[before.id] ?? [],
                { one: lowercaseName(saved.singular), other: lowercaseName(saved.plural) },
                t,
            );
        if (precision) return precision;

        const [marked] = withOwnType([property], saved?.id);
        const wholeTitle = fitsHeader(marked) ? undefined : wholeTitleOf(property);
        if (!wholeTitle) return;

        if (marked.links_to_own_type) {
            return { title: t('properties.own_type_refused_title', { name: property.label }), description: wholeTitle };
        }

        return {
            title: t('properties.kind_refused_title', { name: property.label, kind: t(kindOf(property.kind).label) }),
            description: wholeTitle,
        };
    };

    const notices = (saved?.properties ?? []).flatMap((property) => {
        const using = removed.has(property.id) ? templatesUsing(templates, property.id) : [];
        if (using.length === 0) return [];

        const { count, templates: numbers } = templateNumbers(using, t);

        return [t(`properties.header_notice_${count}`, { name: property.label, templates: numbers })];
    });

    // Another entity type, or another kind, empties what the header shows of each entity.
    // A type that links to itself shows its own properties, as they'll be saved.
    const own = properties.flatMap((property) => (property.id ? [{ ...property, id: property.id }] : []));
    const choices = fieldChoices(
        links?.entityTypes.map((type) => (type.id === saved?.id ? { ...type, properties: own } : type)),
    );
    const fitting = withoutGoneFields(templates, properties, choices);
    const emptied = (saved?.properties ?? []).filter(
        ({ id }) => !removed.has(id) && fieldsOf(templates, id) > fieldsOf(fitting, id),
    );
    notices.push(...emptied.map(({ label }) => t('properties.header_fields_notice', { name: label })));

    const unsorted = propertiesLeavingSortTitle(saved?.sort_title ?? [], withOwnType(properties, saved?.id));
    const leavingOrder = (saved?.properties ?? []).filter(({ id }) => unsorted.has(id));
    notices.push(...leavingOrder.map(({ label }) => t('properties.sort_title_notice', { name: label })));

    // What the card shows of them goes too.
    const cardFields = saved?.layout?.fields ?? {};
    const offCard = (saved?.properties ?? []).filter((property) => {
        const draft = properties.find(({ id }) => id === property.id);
        const chosen = cardFields[property.id] ?? [];

        return draft && keepFields(chosen, draft, choices).length < chosen.length;
    });
    notices.push(...offCard.map(({ label }) => t('properties.layout_fields_notice', { name: label })));

    // Another kind can leave a column of the card.
    const offColumn = (saved?.properties ?? []).filter(({ id }) => {
        const kind = properties.find((property) => property.id === id)?.kind;

        return Object.entries(saved?.layout?.areas ?? {}).some(
            ([area, keys]) => keys.includes(id) && !!kind && !fitsArea(area, kind),
        );
    });
    notices.push(...offColumn.map(({ label }) => t('properties.layout_gallery_notice', { name: label })));

    const merged = removed.size > 0 || emptied.length > 0 ? templatesMergedWithout(fitting, removed) : [];
    if (merged.length > 0) {
        const { count, templates: numbers } = templateNumbers(merged, t);
        notices.push(t(`properties.header_merge_${count}`, { templates: numbers }));
    }

    const labelOf = (key: string) =>
        [...properties, ...propertyDrafts(saved?.properties ?? [])].find((property) => property.key === key)?.label ??
        '';
    for (const { rule, lost } of saved ? lostRules(rules, kept) : []) {
        const sentence = ruleText(rule, labelOf, t);
        notices.push(
            lost
                ? t('properties.rule_changed_notice', { names: t.list(lost.map(labelOf)), rule: sentence })
                : t('properties.rule_gone_notice', { rule: sentence }),
        );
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

    const addable = addableShared(sharing?.properties ?? [], properties);

    const addShared = (shared: SharedProperty) => {
        if (properties.some(({ slug }) => slug === shared.slug)) {
            setRefused({
                title: t('shared_properties.add_refused_title', { name: shared.label }),
                description: t('shared_properties.add_refused', { slug: shared.slug, name: typeName }),
            });
            return;
        }

        change([...properties, draftOfShared(shared, saved?.properties)]);
    };

    const addSharedMenu = addable.length > 0 && (
        <DropdownMenu>
            <DropdownMenuTrigger render={<Button type="button" variant="outline" />}>
                <Share2Icon />
                {t('shared_properties.add')}
                <ChevronDownIcon data-icon="inline-end" />
            </DropdownMenuTrigger>
            <DropdownMenuContent align="start" className="max-w-(--available-width) min-w-56">
                {addable.map((shared) => {
                    const { icon: Icon } = kindOf(shared.kind);

                    return (
                        <DropdownMenuItem key={shared.id} onSelect={() => addShared(shared)}>
                            <Icon />
                            <span className="truncate">{shared.label}</span>
                        </DropdownMenuItem>
                    );
                })}
            </DropdownMenuContent>
        </DropdownMenu>
    );

    return (
        <div className="flex flex-col gap-3">
            {properties.length === 0 ? (
                <div className="flex flex-col items-center gap-3 px-6 py-10 text-center">
                    <span className="bg-muted text-muted-foreground flex size-10 items-center justify-center rounded-full">
                        <ListPlusIcon className="size-5" />
                    </span>
                    <div className="flex flex-col gap-1">
                        <p className="font-medium">{t('properties.empty_title')}</p>
                        <p className="text-muted-foreground max-w-sm text-sm">
                            {t(`${texts}.properties_empty_description`)}
                        </p>
                    </div>
                    <Button type="button" onClick={() => edit(null)}>
                        <PlusIcon />
                        {t('properties.add')}
                    </Button>
                    {addSharedMenu}
                </div>
            ) : (
                <>
                    <DragDropProvider
                        onDragStart={() => setDragging(true)}
                        onDragEnd={(event) => {
                            setDragging(false);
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
                                    onEdit={() => edit(property)}
                                    onDelete={() => remove(property)}
                                />
                            ))}
                        </ul>
                    </DragDropProvider>
                    <div className="flex flex-col items-start gap-2 sm:flex-row sm:flex-wrap">
                        <Button type="button" variant="outline" onClick={() => edit(null)}>
                            <PlusIcon />
                            {t('properties.add')}
                        </Button>
                        {addSharedMenu}
                    </div>
                    <TypeRules
                        typeName={typeName}
                        properties={properties}
                        rules={kept}
                        onChange={(changed) => onChange(properties, withChangedRules(rules, kept, changed))}
                    />
                </>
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
            <RefusalDialog
                refusal={
                    refused ??
                    (serverRefusal
                        ? { title: t('properties.save_refused_title'), description: t(serverRefusal) }
                        : null)
                }
                onClose={() => {
                    if (refused) setRefused(null);
                    else onRefusalSeen();
                }}
            />
            <PropertyDialog
                open={open}
                onOpenChange={setOpen}
                property={editing}
                typeName={typeName}
                takenSlugs={properties.filter(({ key }) => key !== editing?.key).map(({ slug }) => slug)}
                refuse={saved ? refuse : undefined}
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
                <span className="flex min-w-0 flex-1 flex-wrap items-center gap-x-2 gap-y-1">
                    <span className="max-w-full truncate text-sm font-medium">{property.label}</span>
                    {property.required && <Badge variant="secondary">{t('properties.required')}</Badge>}
                    {(property.shared_property_id || property.share) && (
                        <Badge variant="outline">{t('shared_properties.badge')}</Badge>
                    )}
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
