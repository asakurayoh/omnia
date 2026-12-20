import { DragDropProvider } from '@dnd-kit/react';
import { useSortable } from '@dnd-kit/react/sortable';
import { CopyIcon, PlusIcon, Trash2Icon, WandSparklesIcon, XIcon } from 'lucide-react';
import { type KeyboardEvent, useState } from 'react';

import type { TemplateDraft } from '@/components/item-types/header-editor';
import { DragHandle } from '@/components/item-types/drag-handle';
import { kindOf } from '@/components/item-types/property-dialog';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import {
    Popover,
    PopoverContent,
    PopoverDescription,
    PopoverHeader,
    PopoverTitle,
    PopoverTrigger,
} from '@/components/ui/popover';
import { type TranslationKey, useTranslation } from '@/lib/i18n';
import {
    type HeaderProperty,
    fitsHeader,
    maxAffix,
    maxEntries,
    needsSpace,
    optionalEntries,
    renderZone,
    usedProperties,
    type Zone,
} from '@/lib/item-header';
import { reorder } from '@/lib/reorder';
import { cn } from '@/lib/utils';
import type { HeaderEntry } from '@/types';

const zoneLabels: Record<Zone, TranslationKey> = { title: 'header.title', subtitle: 'header.subtitle' };

type Props = {
    template: TemplateDraft;
    index: number;
    sortable: boolean;
    /** The subtitle position: its zone comes first when the subtitle is above the title. */
    above: boolean;
    properties: HeaderProperty[];
    samples: Record<string, string>;
    /** Errors by their path under the template, like `title` or `subtitle.0.prefix`. */
    errors: Record<string, string>;
    /** False once the header has as many templates as it may. */
    canAdd: boolean;
    onChange: (template: TemplateDraft) => void;
    onGenerate: () => void;
    onDuplicate: () => void;
    onDelete: () => void;
};

/** One template of the header: its Title and Subtitle zones, and what can be done with it. */
export function HeaderTemplateCard({
    template,
    index,
    sortable,
    above,
    properties,
    samples,
    errors,
    canAdd,
    onChange,
    onGenerate,
    onDuplicate,
    onDelete,
}: Props) {
    const t = useTranslation();
    const { ref, handleRef, isDragging } = useSortable({ id: template.key, index, disabled: !sortable });
    const zones: Zone[] = above ? ['subtitle', 'title'] : ['title', 'subtitle'];
    const error = errors.title ?? Object.values(errors)[0];

    return (
        <li
            ref={ref}
            className={cn('bg-card rounded-xl border', isDragging && 'relative z-10 shadow-lg')}
            aria-label={t('header.template', { n: index + 1 })}
        >
            <div className="flex items-center gap-1 border-b py-1.5 pr-2 pl-1">
                <DragHandle ref={handleRef} disabled={!sortable} />
                <h4 className="text-sm font-semibold">{t('header.template', { n: index + 1 })}</h4>
                <Button
                    type="button"
                    variant="ghost"
                    size="sm"
                    className="ml-auto"
                    aria-label={t('header.generate_fallbacks')}
                    disabled={!canAdd || optionalEntries(template, properties).length === 0}
                    onClick={onGenerate}
                >
                    <WandSparklesIcon />
                    <span className="hidden sm:inline">{t('header.generate_fallbacks')}</span>
                </Button>
                <Button
                    type="button"
                    variant="ghost"
                    size="icon"
                    aria-label={t('header.duplicate')}
                    disabled={!canAdd}
                    onClick={onDuplicate}
                >
                    <CopyIcon />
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
            </div>
            <div className="flex flex-col gap-3 p-3 sm:p-4">
                {zones.map((zone) => (
                    <div key={zone} className="grid gap-1.5 sm:grid-cols-[6rem_1fr] sm:items-center">
                        <span id={`${template.key}-${zone}`} className="text-sm font-medium">
                            {t(zoneLabels[zone])}
                        </span>
                        <ZoneEditor
                            template={template}
                            zone={zone}
                            properties={properties}
                            samples={samples}
                            errors={errors}
                            onChange={(entries) => onChange({ ...template, [zone]: entries })}
                        />
                    </div>
                ))}
                <FieldError>{t.message(error)}</FieldError>
            </div>
        </li>
    );
}

function ZoneEditor({
    template,
    zone,
    properties,
    samples,
    errors,
    onChange,
}: {
    template: TemplateDraft;
    zone: Zone;
    properties: HeaderProperty[];
    samples: Record<string, string>;
    errors: Record<string, string>;
    onChange: (entries: HeaderEntry[]) => void;
}) {
    const entries = template[zone];
    const chipId = (entry: HeaderEntry) => `${template.key}-${zone}-${entry.property}`;

    return (
        <div
            role="group"
            aria-labelledby={`${template.key}-${zone}`}
            className={cn(
                'flex min-h-11 flex-wrap items-center gap-1.5 rounded-lg border border-dashed p-1.5',
                zone === 'title' && errors.title && 'border-destructive',
            )}
        >
            {entries.length > 0 && (
                <DragDropProvider
                    onDragEnd={(event) => {
                        if (!event.canceled) onChange(reorder(entries, chipId, event));
                    }}
                >
                    <ul className="contents">
                        {entries.map((entry, index) => (
                            <EntryChip
                                key={entry.property}
                                id={chipId(entry)}
                                entry={entry}
                                index={index}
                                zone={zone}
                                spaced={index > 0 && needsSpace(`x${entries[index - 1].suffix}`, `${entry.prefix}x`)}
                                sortable={entries.length > 1}
                                property={properties.find(({ key }) => key === entry.property)}
                                example={renderZone(entries, samples)}
                                errors={{
                                    prefix: errors[`${zone}.${index}.prefix`],
                                    suffix: errors[`${zone}.${index}.suffix`],
                                    property: errors[`${zone}.${index}.property`],
                                }}
                                onChange={(changed) =>
                                    onChange(
                                        entries.map((existing, position) => (position === index ? changed : existing)),
                                    )
                                }
                                onRemove={() => onChange(entries.filter((_, position) => position !== index))}
                            />
                        ))}
                    </ul>
                </DragDropProvider>
            )}
            <AddPropertyMenu
                template={template}
                zone={zone}
                properties={properties}
                onAdd={(property) => onChange([...entries, { property, prefix: '', suffix: '' }])}
            />
        </div>
    );
}

function EntryChip({
    id,
    entry,
    index,
    zone,
    spaced,
    sortable,
    property,
    example,
    errors,
    onChange,
    onRemove,
}: {
    id: string;
    entry: HeaderEntry;
    index: number;
    zone: Zone;
    /** Whether a space joins it to the chip before. */
    spaced: boolean;
    sortable: boolean;
    property: HeaderProperty | undefined;
    /** The zone rendered with the example values. */
    example: string;
    errors: Partial<Record<'prefix' | 'suffix' | 'property', string>>;
    onChange: (entry: HeaderEntry) => void;
    onRemove: () => void;
}) {
    const t = useTranslation();
    const [open, setOpen] = useState(false);
    const { ref, handleRef, isDragging } = useSortable({ id, index, disabled: !sortable });
    const kind = kindOf(property?.kind);
    const label = property?.label ?? entry.property;
    const invalid = Object.values(errors).some(Boolean);

    // Enter would submit the dialog's form, around the popover in the React tree.
    const closeOnEnter = (event: KeyboardEvent) => {
        if (event.key !== 'Enter') return;
        event.preventDefault();
        setOpen(false);
    };

    return (
        <li ref={ref} className={cn('flex items-center gap-1.5', isDragging && 'relative z-10')}>
            {spaced && (
                <span aria-hidden title={t('header.space')} className="text-muted-foreground self-end pb-1 text-xs">
                    ␣
                </span>
            )}
            <div
                className={cn(
                    'bg-card flex h-8 items-center rounded-md border shadow-xs',
                    isDragging && 'shadow-lg',
                    invalid && 'border-destructive',
                )}
            >
                <DragHandle ref={handleRef} disabled={!sortable} className="p-1" />
                <Popover open={open} onOpenChange={setOpen}>
                    <PopoverTrigger
                        className="focus-visible:ring-ring/50 hover:bg-accent flex h-full items-center gap-1.5 rounded-sm px-1 text-sm font-medium outline-none focus-visible:ring-[3px]"
                        aria-invalid={invalid}
                    >
                        <kind.icon className="text-muted-foreground size-3.5 shrink-0" />
                        {entry.prefix && <Affix text={entry.prefix} />}
                        <span className="max-w-40 truncate">{label}</span>
                        {entry.suffix && <Affix text={entry.suffix} />}
                    </PopoverTrigger>
                    <PopoverContent align="start" className="w-80 gap-4 p-4">
                        <PopoverHeader>
                            <PopoverTitle>
                                {t(zone === 'title' ? 'header.in_title' : 'header.in_subtitle', { name: label })}
                            </PopoverTitle>
                            <PopoverDescription className="text-xs">
                                {t('header.affixes_description')}
                            </PopoverDescription>
                        </PopoverHeader>
                        <div className="grid grid-cols-2 gap-3">
                            {(['prefix', 'suffix'] as const).map((side) => (
                                <Field key={side} data-invalid={!!errors[side]}>
                                    <FieldLabel htmlFor={`${id}-${side}`}>{t(`header.${side}`)}</FieldLabel>
                                    <Input
                                        id={`${id}-${side}`}
                                        value={entry[side]}
                                        maxLength={maxAffix}
                                        autoComplete="off"
                                        spellCheck={false}
                                        aria-invalid={!!errors[side]}
                                        onKeyDown={closeOnEnter}
                                        onChange={(event) => onChange({ ...entry, [side]: event.target.value })}
                                    />
                                    <FieldError>{t.message(errors[side])}</FieldError>
                                </Field>
                            ))}
                        </div>
                        <p className="text-muted-foreground text-xs">
                            {t('header.example')} <span className="text-foreground whitespace-pre-wrap">{example}</span>
                        </p>
                    </PopoverContent>
                </Popover>
                <button
                    type="button"
                    aria-label={t('header.remove', { name: label })}
                    onClick={onRemove}
                    className="text-muted-foreground hover:text-foreground focus-visible:ring-ring/50 rounded-sm p-1.5 outline-none focus-visible:ring-[3px]"
                >
                    <XIcon className="size-3.5" />
                </button>
            </div>
        </li>
    );
}

/** A prefix or a suffix, its spaces made visible. */
function Affix({ text }: { text: string }) {
    return (
        <span className="bg-muted text-muted-foreground rounded px-1 font-mono text-xs">
            {text.replaceAll(' ', '␣')}
        </span>
    );
}

/**
 * The properties a zone can add. A property already in the zone isn't listed; one that can't be in a header, or that is
 * in the template's other zone, is greyed out with the reason.
 */
function AddPropertyMenu({
    template,
    zone,
    properties,
    onAdd,
}: {
    template: TemplateDraft;
    zone: Zone;
    properties: HeaderProperty[];
    onAdd: (property: string) => void;
}) {
    const t = useTranslation();
    const inZone = new Set(template[zone].map(({ property }) => property));
    const inTemplate = new Set(usedProperties([template]));
    const listed = properties.filter(({ key }) => !inZone.has(key));
    const available = listed.filter(({ key, kind }) => fitsHeader(kind) && !inTemplate.has(key));
    const ineligible = listed.filter(({ kind }) => !fitsHeader(kind));
    const elsewhere = listed.filter(({ key, kind }) => fitsHeader(kind) && inTemplate.has(key));
    const unavailable: [HeaderProperty, TranslationKey][] = [
        ...ineligible.map((property): [HeaderProperty, TranslationKey] => [
            property,
            property.kind === 'long_text' ? 'header.too_long' : 'header.not_eligible',
        ]),
        ...elsewhere.map((property): [HeaderProperty, TranslationKey] => [property, 'header.in_template']),
    ];

    return (
        <DropdownMenu>
            <DropdownMenuTrigger
                render={
                    <Button
                        type="button"
                        variant="ghost"
                        size="sm"
                        className="text-muted-foreground"
                        disabled={listed.length === 0 || template[zone].length >= maxEntries}
                    />
                }
            >
                <PlusIcon />
                {t('properties.add')}
            </DropdownMenuTrigger>
            <DropdownMenuContent align="start" className="w-72">
                {available.map((property) => {
                    const kind = kindOf(property.kind);

                    return (
                        <DropdownMenuItem key={property.key} onSelect={() => onAdd(property.key)}>
                            <kind.icon />
                            <span className="truncate">{property.label}</span>
                            <span className="text-muted-foreground ml-auto pl-3 text-xs">{t(kind.label)}</span>
                        </DropdownMenuItem>
                    );
                })}
                {available.length > 0 && unavailable.length > 0 && <DropdownMenuSeparator />}
                {unavailable.map(([property, reason]) => {
                    const kind = kindOf(property.kind);

                    return (
                        <DropdownMenuItem key={property.key} disabled>
                            <kind.icon />
                            <span className="truncate">{property.label}</span>
                            <span className="text-muted-foreground ml-auto pl-3 text-xs whitespace-nowrap">
                                {t(kind.label)} · {t(reason)}
                            </span>
                        </DropdownMenuItem>
                    );
                })}
            </DropdownMenuContent>
        </DropdownMenu>
    );
}
