import { CollisionPriority, type Draggable, type Plugins } from '@dnd-kit/abstract';
import { Accessibility, type DragEndEvent, type DragOverEvent, type DragStartEvent } from '@dnd-kit/dom';
import { move } from '@dnd-kit/helpers';
import { DragDropProvider, type DragDropEventHandlers, useDroppable } from '@dnd-kit/react';
import { useSortable } from '@dnd-kit/react/sortable';
import { EyeIcon } from 'lucide-react';
import { type CSSProperties, type ReactNode, useEffect, useRef, useState } from 'react';

import { ChipSettings, SettingsExample } from '@/components/types/chip-controls';
import { DragHandle } from '@/components/types/drag-handle';
import { EntityFieldsEditor } from '@/components/types/entity-fields-editor';
import { LayoutPreviewDialog } from '@/components/types/layout-preview';
import { ShownValue } from '@/components/shown-value';
import { kindOf } from '@/components/types/property-dialog';
import { useTypeFamily } from '@/components/types/type-family';
import { Button } from '@/components/ui/button';
import { FieldError } from '@/components/ui/field';
import { useEscapeCancelsDrag } from '@/hooks/use-escape-cancels-drag';
import { useFormats } from '@/hooks/use-formats';
import { fieldChoices } from '@/lib/entity-fields';
import { errorsUnder } from '@/lib/field-errors';
import { type Translate, type TranslationKey, useTranslation } from '@/lib/i18n';
import {
    type Board,
    boardOf,
    fitsArea,
    type Layout,
    type LayoutProperty,
    reachable,
    settleBoard,
    withFields,
} from '@/lib/item-layout';
import { sampleTitleValues, withCardValues } from '@/lib/sample-values';
import { cn } from '@/lib/utils';
import type { EntityField, Gender, TypeHeader } from '@/types';

/** A list of the step, by its name: `available`, or an area of the card. */
type Place = string;

/** Where the pointer took hold of the dragged row: its width then, and the pointer's place across it, from 0 to 1. */
type Hold = { width: number; at: number };

type Props = {
    value: Layout;
    onChange: (value: Layout) => void;
    /** The type's properties, in their order. */
    properties: LayoutProperty[];
    /** The type's names and header, for the preview. */
    singular: string;
    gender: Gender;
    header: TypeHeader;
    /** The form's errors; those under `layout` are shown. */
    errors: Partial<Record<string, string>>;
};

/**
 * Step 4 of the wizard: Available properties, then a card whose areas, which the type's family gives, the properties
 * are dragged into, and its preview. A property placed there that links to entities chooses what shows of each one.
 * Each property is in one place. A drag moves it in a copy of the lists, which only becomes the layout once it is
 * dropped; Escape puts everything back.
 */
export function LayoutEditor({ value, onChange, properties, singular, gender, header, errors }: Props) {
    const t = useTranslation();
    const { texts, areas, moves, links } = useTypeFamily();
    const names: Record<Place, TranslationKey> = {
        available: 'layout.available',
        ...Object.fromEntries(areas.flat().map(({ name, label }) => [name, label])),
    };
    const [previewing, setPreviewing] = useState(false);
    const [dragged, setDragged] = useState<Board | null>(null);
    const [hold, setHold] = useState<Hold | null>(null);
    // The board as the last drag event left it, read by the next event and by the announcements before React renders.
    const latest = useRef<Board | null>(null);
    const keys = properties.map(({ key }) => key);
    const board = dragged ?? boardOf(keys, value.areas);
    const error = Object.entries(errors).find(([path, message]) => path.startsWith('layout') && message)?.[1];

    const labelOf = (key: unknown) => properties.find((property) => property.key === key)?.label ?? String(key);
    const placeOf = (id: unknown): Place | undefined => {
        const current = latest.current ?? board;
        if (typeof id === 'string' && id in current) return id;

        return Object.keys(current).find((place) => current[place].includes(String(id)));
    };
    const placeName = (id: unknown) => {
        const place = placeOf(id);

        return place ? t(names[place]) : '';
    };
    const describe = useRef({ t, labelOf, placeOf, placeName });
    describe.current = { t, labelOf, placeOf, placeName };
    const [plugins] = useState(() => announcements(describe, t(`${texts}.layout_instructions`)));
    const dragging = dragged !== null;
    // The last arrow key of a keyboard drag; none during a drag by pointer, even if an arrow key is pressed.
    const arrow = useRef<string | null>(null);
    const byKeyboard = useRef(false);
    // During a keyboard drag, dnd-kit picks the closest of the lists, and of their properties, that the family's moves
    // allow. Without them, the wide area of an item's card, nearer than its right column, would catch the right arrow.
    const accepts =
        (place: Place) =>
        ({ id, type }: Draggable) => {
            const kind = properties.find(({ key }) => key === id)?.kind;
            if (type !== 'property' || !kind) return false;
            if (!arrow.current) return fitsArea(place, kind);

            const from = describe.current.placeOf(id);

            return !!from && reachable(moves, from, arrow.current, kind).includes(place);
        };

    useEscapeCancelsDrag(dragging);
    useEffect(() => {
        if (!dragging) return;

        const track = (event: KeyboardEvent) => {
            if (byKeyboard.current && event.key.startsWith('Arrow')) arrow.current = event.key;
        };
        window.addEventListener('keydown', track, true);

        return () => window.removeEventListener('keydown', track, true);
    }, [dragging]);

    const onDragStart: DragDropEventHandlers['onDragStart'] = (event) => {
        arrow.current = null;
        byKeyboard.current = event.operation.activatorEvent instanceof KeyboardEvent;
        const row = event.operation.source?.element?.getBoundingClientRect();
        setHold(
            row && row.width > 0 && !byKeyboard.current
                ? { width: row.width, at: (event.operation.position.current.x - row.left) / row.width }
                : null,
        );
        latest.current = board;
        setDragged(board);
    };

    const onDragOver: DragDropEventHandlers['onDragOver'] = (event) => {
        const current = latest.current;
        if (!current) return;

        const moved = settleBoard(move(current, event), keys);
        // Available properties keep the type's order, so reordering among them changes nothing.
        if (samePlaces(moved, current)) {
            event.preventDefault();
            return;
        }

        latest.current = moved;
        setDragged(moved);
    };

    const onDragEnd: DragDropEventHandlers['onDragEnd'] = (event) => {
        const dropped = latest.current;
        setDragged(null);
        if (event.canceled || !dropped) {
            latest.current = null;
            return;
        }

        const { available: _available, ...areas } = dropped;
        if (!samePlaces(boardOf(keys, areas), boardOf(keys, value.areas))) onChange({ ...value, areas });
    };

    const settingsOf = (property: LayoutProperty) =>
        links?.entityTypes.some(({ id }) => property.kind === 'entity' && id === property.entity_type_id) && (
            <EntityFields
                property={property}
                properties={properties}
                fields={value.fields[property.key] ?? []}
                errors={errorsUnder(errors as Record<string, string>, `layout.fields.${property.slug}`)}
                onChange={(fields) => onChange({ ...value, fields: withFields(value.fields, property.key, fields) })}
            />
        );

    return (
        <DragDropProvider plugins={plugins} onDragStart={onDragStart} onDragOver={onDragOver} onDragEnd={onDragEnd}>
            <section className="flex flex-col gap-2">
                <h3 className="font-medium">{t('layout.available')}</h3>
                <Zone
                    id="available"
                    label={t('layout.available')}
                    accept={accepts('available')}
                    className="flex-row flex-wrap"
                >
                    {board.available.length === 0 && (
                        <li className="text-muted-foreground self-center px-1.5 text-sm">{t('layout.all_placed')}</li>
                    )}
                    <Chips
                        keys={board.available}
                        place="available"
                        properties={properties}
                        accept={accepts}
                        hold={hold}
                    />
                </Zone>
                <p className="text-muted-foreground text-xs">{t('layout.available_description')}</p>
            </section>
            <section className="flex flex-col gap-2">
                <div className="flex items-center justify-between gap-3">
                    <h3 className="font-medium">{t('layout.card')}</h3>
                    <Button type="button" variant="outline" size="sm" onClick={() => setPreviewing(true)}>
                        <EyeIcon />
                        {t('layout.preview')}
                    </Button>
                </div>
                <div className={cn('bg-card rounded-xl border shadow-xs', error && 'border-destructive')}>
                    <p className="text-muted-foreground border-b px-4 py-2.5 text-sm italic">
                        {t('layout.header_strip')}
                    </p>
                    <div className="flex flex-col gap-2 p-2 sm:gap-3 sm:p-3">
                        {areas.map((row) => (
                            <div
                                key={row[0].name}
                                className={cn('grid gap-2 sm:gap-3', row.length === 2 ? 'grid-cols-2' : 'grid-cols-1')}
                            >
                                {row.map(({ name, label }) => (
                                    <Zone key={name} id={name} label={t(label)} accept={accepts(name)}>
                                        <Chips
                                            keys={board[name]}
                                            place={name}
                                            properties={properties}
                                            accept={accepts}
                                            hold={hold}
                                            settingsOf={settingsOf}
                                        />
                                    </Zone>
                                ))}
                            </div>
                        ))}
                    </div>
                </div>
                <FieldError>{t.message(error)}</FieldError>
            </section>
            <LayoutPreviewDialog
                open={previewing}
                onOpenChange={setPreviewing}
                singular={singular}
                gender={gender}
                header={header}
                layout={value}
                properties={properties}
            />
        </DragDropProvider>
    );
}

function samePlaces(a: Board, b: Board): boolean {
    return Object.keys(a).every(
        (place) => a[place].length === b[place].length && a[place].every((key, index) => b[place][index] === key),
    );
}

/** What dnd-kit tells screen readers, by the names of the properties and of the places, in the page's language. */
function announcements(
    describe: {
        current: { t: Translate; labelOf: (key: unknown) => string; placeName: (id: unknown) => string };
    },
    instructions: string,
) {
    return (defaults: Plugins) => [
        ...defaults,
        Accessibility.configure({
            screenReaderInstructions: { draggable: instructions },
            announcements: {
                dragstart: ({ operation: { source } }: DragStartEvent) =>
                    source
                        ? describe.current.t('layout.picked_up', { name: describe.current.labelOf(source.id) })
                        : undefined,
                dragover: ({ operation: { source, target } }: DragOverEvent) =>
                    source && target && source.id !== target.id
                        ? describe.current.t('layout.moved', {
                              name: describe.current.labelOf(source.id),
                              area: describe.current.placeName(target.id),
                          })
                        : undefined,
                dragend: ({ operation: { source }, canceled }: DragEndEvent) => {
                    if (!source) return;
                    const name = describe.current.labelOf(source.id);

                    return canceled
                        ? describe.current.t('layout.canceled', { name })
                        : describe.current.t('layout.dropped', { name, area: describe.current.placeName(source.id) });
                },
            },
        }),
    ];
}

type Accept = (source: Draggable) => boolean;

/** Available properties or an area of the card: a list properties are dropped in, even while it is empty. */
function Zone({
    id,
    label,
    accept,
    className,
    children,
}: {
    id: Place;
    label: string;
    accept: Accept;
    className?: string;
    children: ReactNode;
}) {
    const { ref, isDropTarget } = useDroppable({
        id,
        type: 'place',
        accept,
        collisionPriority: CollisionPriority.Low,
    });

    return (
        <ul
            ref={ref}
            aria-label={label}
            className={cn(
                'flex min-h-12 min-w-0 flex-col items-start gap-1.5 rounded-lg border border-dashed p-1.5 transition-colors',
                isDropTarget && 'border-foreground/30 bg-muted/50',
                className,
            )}
        >
            {children}
        </ul>
    );
}

function Chips({
    keys,
    place,
    properties,
    accept,
    hold,
    settingsOf,
}: {
    keys: string[];
    place: Place;
    properties: LayoutProperty[];
    accept: (place: Place) => Accept;
    hold: Hold | null;
    /** What a placed property can set, if anything. */
    settingsOf?: (property: LayoutProperty) => ReactNode;
}) {
    return keys.map((key, index) => {
        const property = properties.find((candidate) => candidate.key === key);

        return (
            property && (
                <Chip key={key} property={property} index={index} place={place} accept={accept(place)} hold={hold}>
                    {settingsOf?.(property)}
                </Chip>
            )
        );
    });
}

function Chip({
    property,
    index,
    place,
    accept,
    hold,
    children,
}: {
    property: LayoutProperty;
    index: number;
    place: Place;
    accept: Accept;
    hold: Hold | null;
    /** Its settings, at its end, but while it is dragged. */
    children?: ReactNode;
}) {
    const t = useTranslation();
    const { ref, handleRef, isDragging } = useSortable({
        id: property.key,
        index,
        group: place,
        type: 'property',
        accept,
    });
    const kind = kindOf(property.kind);

    // In an area, the row spans the area, so that the arrow keys find the area beside it or above it rather than the
    // rest of its own row. The chip spans the row once placed, and keeps its compact size while it is dragged: dnd-kit
    // sizes the dragged row to the placeholder it leaves in the list, which shows the drop position as a dashed
    // outline. As the row widens or narrows, dnd-kit keeps the pointer at the same fraction of it; the offset keeps the
    // chip where the pointer took hold of it. Only the dragged row uses it: the placeholder is a copy of the row.
    return (
        <li
            ref={ref}
            className={cn(
                'group flex max-w-full rounded-md data-dnd-placeholder:visible! data-dnd-placeholder:outline data-dnd-placeholder:-outline-offset-1 data-dnd-placeholder:outline-dashed data-dnd-placeholder:outline-foreground/30',
                place !== 'available' && 'self-stretch',
                isDragging && 'relative z-10',
            )}
        >
            <div
                className={cn(
                    'bg-card flex h-8 max-w-full items-center gap-1.5 rounded-md border pr-2.5 text-sm font-medium shadow-xs group-data-dnd-dragging:ml-(--hold-offset) group-data-dnd-placeholder:invisible',
                    place !== 'available' && !isDragging && 'w-full',
                    isDragging && 'shadow-lg',
                )}
                style={
                    isDragging && hold
                        ? ({ '--hold-offset': `calc((100% - ${hold.width}px) * ${hold.at})` } as CSSProperties)
                        : undefined
                }
            >
                <DragHandle
                    ref={handleRef}
                    disabled={false}
                    label={t('layout.move', { name: property.label })}
                    className="p-1"
                />
                <kind.icon className="text-muted-foreground size-4 shrink-0" />
                <span className="truncate">{property.label}</span>
                {!isDragging && children}
            </div>
        </li>
    );
}

/** The button of a placed property that links to entities, and the fields it shows of each. */
function EntityFields({
    property,
    properties,
    fields,
    errors,
    onChange,
}: {
    property: LayoutProperty;
    /** Every property of the type, which the examples go through in their order. */
    properties: LayoutProperty[];
    fields: EntityField[];
    /** Errors by their path under the fields, like `0.prefix`. */
    errors: Record<string, string>;
    onChange: (fields: EntityField[]) => void;
}) {
    const t = useTranslation();
    const { examples, links } = useTypeFamily();
    const [button, setButton] = useState<HTMLSpanElement | null>(null);
    const formats = useFormats();
    const titleValues = sampleTitleValues(properties, examples, formats, links?.entityTypes);
    const values = withCardValues(properties, titleValues, formats, { [property.key]: fields });

    return (
        <span ref={setButton} className="-mr-2 ml-auto flex shrink-0">
            <ChipSettings
                label={t('layout.fields', { name: property.label })}
                title={t('layout.on_card', { name: property.label })}
                description={t('layout.fields_description')}
                chip={button?.closest('li') ?? null}
                invalid={Object.values(errors).some(Boolean)}
                wide
            >
                {(closeOnEnter) => (
                    <>
                        <EntityFieldsEditor
                            fields={fields}
                            choices={fieldChoices(links?.entityTypes)(property)}
                            errors={errors}
                            onChange={onChange}
                            onKeyDown={closeOnEnter}
                        />
                        <SettingsExample className="text-foreground">
                            <ShownValue value={values[property.key]} />
                        </SettingsExample>
                    </>
                )}
            </ChipSettings>
        </span>
    );
}
