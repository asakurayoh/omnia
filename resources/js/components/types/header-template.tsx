import { DragDropProvider, useDroppable } from '@dnd-kit/react';
import { useSortable } from '@dnd-kit/react/sortable';
import { CopyIcon, PlusIcon, SlidersHorizontalIcon, Trash2Icon, WandSparklesIcon, XIcon } from 'lucide-react';
import { type KeyboardEvent, useCallback, useRef, useState } from 'react';

import { HeaderText, secondaryText } from '@/components/header-text';
import { DisplayField } from '@/components/types/display-field';
import type { TemplateDraft } from '@/components/types/header-editor';
import { DragHandle } from '@/components/types/drag-handle';
import { EntityFieldsEditor } from '@/components/types/entity-fields-editor';
import { useTypeFamily } from '@/components/types/type-family';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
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
import { useEscapeCancelsDrag } from '@/hooks/use-escape-cancels-drag';
import { fieldChoices } from '@/lib/entity-fields';
import { errorsUnder } from '@/lib/field-errors';
import { type TranslationKey, useTranslation } from '@/lib/i18n';
import {
    addableProperties,
    entriesOf,
    type HeaderProperty,
    maxAffix,
    needsSpace,
    newEntry,
    optionalEntries,
    renderZone,
    type Segment,
    type TitleValues,
    type Zone,
    zoneEntered,
} from '@/lib/item-header';
import { keepsDrop, regroup } from '@/lib/reorder';
import { lowercaseName } from '@/lib/text';
import { cn } from '@/lib/utils';
import type { EntityField, HeaderEntry } from '@/types';

const zoneLabels: Record<Zone, TranslationKey> = { title: 'header.title', subtitle: 'header.subtitle' };

/** Below the chips' own targets, so a zone's droppable only catches a drop where no chip is. */
const belowChips = 1;

const chipButton =
    'text-muted-foreground hover:text-foreground focus-visible:ring-ring/50 rounded-sm p-1.5 outline-none focus-visible:ring-[3px]';

type Props = {
    template: TemplateDraft;
    index: number;
    sortable: boolean;
    /** The subtitle position: its zone comes first when the subtitle is above the title. */
    above: boolean;
    properties: HeaderProperty[];
    samples: TitleValues;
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
    const card = useRef<HTMLLIElement | null>(null);
    const cardRef = useCallback(
        (element: HTMLLIElement | null) => {
            ref(element);
            card.current = element;
        },
        [ref],
    );
    const [drag, setDrag] = useState<{ before: TemplateDraft; property: string } | null>(null);
    useEscapeCancelsDrag(drag !== null);
    const zones: Zone[] = above ? ['subtitle', 'title'] : ['title', 'subtitle'];
    const error = errors.title ?? Object.values(errors)[0];
    const entered = drag ? zoneEntered(drag.before, template, drag.property) : undefined;
    const chipId = (entry: HeaderEntry) => `${template.key}-${entry.property}`;

    return (
        <li
            ref={cardRef}
            className={cn('bg-card rounded-xl border', isDragging && 'relative z-10 shadow-lg')}
            aria-label={t('header.template', { n: index + 1 })}
        >
            <div className="flex items-center gap-1 border-b py-0.5 pr-2 pl-1">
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
            <DragDropProvider
                onDragStart={(event) => {
                    const entry = entriesOf(template).find((entry) => chipId(entry) === event.operation.source?.id);
                    if (entry) setDrag({ before: template, property: entry.property });
                }}
                onDragOver={(event) =>
                    onChange({
                        ...template,
                        ...regroup({ title: template.title, subtitle: template.subtitle }, chipId, event),
                    })
                }
                onDragEnd={(event) => {
                    const box = card.current?.getBoundingClientRect();
                    const drop = {
                        canceled: event.canceled,
                        keyboard: event.operation.activatorEvent instanceof window.KeyboardEvent,
                        point: event.operation.position.current,
                    };
                    if (drag && box && !keepsDrop(drop, box)) onChange(drag.before);
                    setDrag(null);
                }}
            >
                <div className="flex flex-col gap-1.5 p-2 sm:p-2.5">
                    {zones.map((zone) => (
                        <div key={zone} className="grid gap-1.5 sm:grid-cols-[6rem_1fr] sm:items-center">
                            <span id={`${template.key}-${zone}`} className="text-sm font-medium">
                                {t(zoneLabels[zone])}
                            </span>
                            <ZoneEditor
                                template={template}
                                zone={zone}
                                chipId={chipId}
                                entered={entered === zone}
                                properties={properties}
                                samples={samples}
                                errors={errors}
                                onChange={(entries) => onChange({ ...template, [zone]: entries })}
                            />
                        </div>
                    ))}
                    <FieldError>{t.message(error)}</FieldError>
                </div>
            </DragDropProvider>
        </li>
    );
}

function ZoneEditor({
    template,
    zone,
    chipId,
    entered,
    properties,
    samples,
    errors,
    onChange,
}: {
    template: TemplateDraft;
    zone: Zone;
    chipId: (entry: HeaderEntry) => string;
    /** Whether a chip dragged from the other zone is in it. */
    entered: boolean;
    properties: HeaderProperty[];
    samples: TitleValues;
    errors: Record<string, string>;
    onChange: (entries: HeaderEntry[]) => void;
}) {
    const entries = template[zone];
    const { ref } = useDroppable({ id: zone, collisionPriority: belowChips });

    return (
        <div
            ref={ref}
            role="group"
            aria-labelledby={`${template.key}-${zone}`}
            className={cn(
                'flex min-h-9 flex-wrap items-center gap-1.5 rounded-lg border border-dashed p-0.5',
                zone === 'title' && errors.title && 'border-destructive',
                entered && 'border-primary border-solid',
            )}
        >
            {entries.length > 0 && (
                <ul className="contents">
                    {entries.map((entry, index) => (
                        <EntryChip
                            key={entry.property}
                            id={chipId(entry)}
                            entry={entry}
                            index={index}
                            zone={zone}
                            spaced={index > 0 && needsSpace(`x${entries[index - 1].suffix}`, `${entry.prefix}x`)}
                            sortable={entriesOf(template).length > 1}
                            property={properties.find(({ key }) => key === entry.property)}
                            example={renderZone(entries, samples)}
                            errors={errorsUnder(errors, `${zone}.${index}`)}
                            onChange={(changed) =>
                                onChange(entries.map((existing, position) => (position === index ? changed : existing)))
                            }
                            onRemove={() => onChange(entries.filter((_, position) => position !== index))}
                        />
                    ))}
                </ul>
            )}
            <AddPropertyMenu
                template={template}
                properties={properties}
                onAdd={(property) => onChange([...entries, newEntry(property)])}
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
    example: Segment[];
    /** Errors by their path under the entry, like `prefix` or `fields.0.prefix`. */
    errors: Record<string, string>;
    onChange: (entry: HeaderEntry) => void;
    onRemove: () => void;
}) {
    const t = useTranslation();
    const [open, setOpen] = useState(false);
    const [chip, setChip] = useState<HTMLDivElement | null>(null);
    const { ref, handleRef, isDragging } = useSortable({ id, index, group: zone, disabled: !sortable });
    const label = property?.label ?? entry.property;
    const { links } = useTypeFamily();
    const entityType = links?.entityTypes.find(({ id }) => id === property?.entity_type_id);
    const linksToEntities = property?.kind === 'entity' && !!entityType;
    const invalid = Object.values(errors).some(Boolean);

    // Enter would submit the dialog's form, around the popover in the React tree.
    const closeOnEnter = (event: KeyboardEvent) => {
        if (event.key !== 'Enter') return;
        event.preventDefault();
        setOpen(false);
    };

    // Once there are fields, the display is each one's: the first takes that of the whole.
    const changeFields = (fields: EntityField[]) => {
        const first = entry.fields.length === 0;
        onChange({
            ...entry,
            secondary: false,
            fields: first ? fields.map((field) => ({ ...field, secondary: entry.secondary })) : fields,
        });
    };

    const shownExample = (
        <p className="text-muted-foreground text-xs">
            {t('header.example')}{' '}
            <span className={cn('text-sm whitespace-pre-wrap', zone === 'title' && 'text-foreground font-semibold')}>
                <HeaderText segments={example} />
            </span>
        </p>
    );

    return (
        <li ref={ref} className={cn('flex items-center gap-1.5', isDragging && 'relative z-10')}>
            {spaced && (
                <span aria-hidden title={t('header.space')} className="text-muted-foreground self-end pb-1 text-xs">
                    ␣
                </span>
            )}
            <div
                ref={setChip}
                className={cn(
                    'bg-card flex h-6.5 items-center rounded-md border shadow-xs',
                    isDragging && 'shadow-lg',
                    invalid && 'border-destructive',
                )}
            >
                <DragHandle ref={handleRef} disabled={!sortable} className="p-1" />
                <span className="flex items-center gap-1.5 px-1 text-sm font-medium">
                    {entry.prefix && <Affix text={entry.prefix} />}
                    <span className={cn('max-w-40 truncate', entry.secondary && secondaryText)}>{label}</span>
                    {entry.suffix && <Affix text={entry.suffix} />}
                </span>
                <Popover open={open} onOpenChange={setOpen}>
                    <PopoverTrigger
                        aria-label={t('header.affixes', { name: label })}
                        aria-invalid={invalid}
                        className={chipButton}
                    >
                        <SlidersHorizontalIcon className="size-3.5" />
                    </PopoverTrigger>
                    <PopoverContent
                        anchor={chip}
                        align="start"
                        className={cn(
                            'max-h-(--available-height) max-w-[calc(100vw-1rem)] gap-4 overflow-y-auto p-4',
                            linksToEntities ? 'w-88' : 'w-80',
                        )}
                    >
                        <PopoverHeader>
                            <PopoverTitle>
                                {t(zone === 'title' ? 'header.in_title' : 'header.in_subtitle', { name: label })}
                            </PopoverTitle>
                            <PopoverDescription className="text-xs">
                                {t('header.affixes_description')}
                            </PopoverDescription>
                        </PopoverHeader>
                        {linksToEntities && (
                            <>
                                <EntityFieldsEditor
                                    fields={entry.fields}
                                    choices={fieldChoices([entityType])(property)}
                                    errors={errorsUnder(errors, 'fields')}
                                    onChange={changeFields}
                                    onKeyDown={closeOnEnter}
                                />
                                {shownExample}
                                <h5 className="border-t pt-4 font-medium">
                                    {property.multiple
                                        ? t(`header.around_all_${entityType.gender}`, {
                                              names: lowercaseName(entityType.plural),
                                          })
                                        : t('header.around_value')}
                                </h5>
                            </>
                        )}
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
                        {entry.fields.length === 0 && (
                            <DisplayField
                                id={`${id}-display`}
                                secondary={entry.secondary}
                                onChange={(secondary) => onChange({ ...entry, secondary })}
                            />
                        )}
                        {!linksToEntities && shownExample}
                    </PopoverContent>
                </Popover>
                <button
                    type="button"
                    aria-label={t('header.remove', { name: label })}
                    onClick={onRemove}
                    className={chipButton}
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

/** The properties a zone can add, by name; with none left, its button is disabled. */
function AddPropertyMenu({
    template,
    properties,
    onAdd,
}: {
    template: TemplateDraft;
    properties: HeaderProperty[];
    onAdd: (property: string) => void;
}) {
    const t = useTranslation();
    const available = addableProperties(template, properties);

    return (
        <DropdownMenu>
            <DropdownMenuTrigger
                render={
                    <Button
                        type="button"
                        variant="ghost"
                        size="sm"
                        className="text-muted-foreground h-6.5 px-2 has-[>svg]:px-2"
                        disabled={available.length === 0}
                    />
                }
            >
                <PlusIcon />
                {t('properties.add')}
            </DropdownMenuTrigger>
            <DropdownMenuContent align="start" className="w-72">
                {available.map((property) => (
                    <DropdownMenuItem key={property.key} onSelect={() => onAdd(property.key)}>
                        <span className="truncate">{property.label}</span>
                    </DropdownMenuItem>
                ))}
            </DropdownMenuContent>
        </DropdownMenu>
    );
}
