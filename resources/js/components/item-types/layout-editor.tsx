import { CollisionPriority, type Draggable, type Plugins } from '@dnd-kit/abstract';
import { Accessibility, type DragEndEvent, type DragOverEvent, type DragStartEvent } from '@dnd-kit/dom';
import { move } from '@dnd-kit/helpers';
import { DragDropProvider, type DragDropEventHandlers, useDroppable } from '@dnd-kit/react';
import { useSortable } from '@dnd-kit/react/sortable';
import { EyeIcon } from 'lucide-react';
import { type CSSProperties, type ReactNode, useEffect, useRef, useState } from 'react';

import { DragHandle } from '@/components/item-types/drag-handle';
import { LayoutPreviewDialog } from '@/components/item-types/layout-preview';
import { kindOf } from '@/components/item-types/property-dialog';
import { Button } from '@/components/ui/button';
import { FieldError } from '@/components/ui/field';
import { useEscapeCancelsDrag } from '@/hooks/use-escape-cancels-drag';
import { type Translate, useTranslation } from '@/lib/i18n';
import { type Board, boardOf, type LayoutProperty, settleBoard } from '@/lib/item-layout';
import { cn } from '@/lib/utils';
import type { Gender, ItemHeader, ItemLayout } from '@/types';

type Place = keyof Board;

/** Where the pointer took hold of the dragged row: its width then, and the pointer's place across it, from 0 to 1. */
type Hold = { width: number; at: number };

/**
 * Where each arrow key may take a property during a keyboard drag, by the list it is in: up and down within a list,
 * then to the list above or below it; left and right between the two columns. dnd-kit then picks the closest of the
 * lists, and of their properties, that this allows. Without it, the wide area, nearer than the right column, would
 * catch the right arrow.
 */
const keyboardMoves: Record<Place, Partial<Record<string, Place[]>>> = {
    available: { ArrowDown: ['left', 'right'] },
    left: { ArrowUp: ['left', 'available'], ArrowDown: ['left', 'wide'], ArrowRight: ['right'] },
    right: { ArrowUp: ['right', 'available'], ArrowDown: ['right', 'wide'], ArrowLeft: ['left'] },
    wide: { ArrowUp: ['wide', 'left', 'right'], ArrowDown: ['wide'] },
};

const placeNames: Record<Place, 'layout.available' | 'layout.left' | 'layout.right' | 'layout.wide'> = {
    available: 'layout.available',
    left: 'layout.left',
    right: 'layout.right',
    wide: 'layout.wide',
};

type Props = {
    value: ItemLayout;
    onChange: (value: ItemLayout) => void;
    /** The type's properties, in their order. */
    properties: LayoutProperty[];
    /** The item type's names and header, for the preview. */
    singular: string;
    gender: Gender;
    header: ItemHeader;
    /** The form's errors; those under `layout` are shown. */
    errors: Partial<Record<string, string>>;
};

/**
 * Step 4 of the item type wizard: Available properties, then a card whose two columns and wide area the properties are
 * dragged into, and its preview. Each property is in one place. A drag moves it in a copy of the lists, which only
 * becomes the layout once it is dropped; Escape puts everything back.
 */
export function LayoutEditor({ value, onChange, properties, singular, gender, header, errors }: Props) {
    const t = useTranslation();
    const [previewing, setPreviewing] = useState(false);
    const [dragged, setDragged] = useState<Board | null>(null);
    const [hold, setHold] = useState<Hold | null>(null);
    // The board as the last drag event left it, read by the next event and by the announcements before React renders.
    const latest = useRef<Board | null>(null);
    const keys = properties.map(({ key }) => key);
    const board = dragged ?? boardOf(keys, value);
    const error = Object.entries(errors).find(([path, message]) => path.startsWith('layout') && message)?.[1];

    const labelOf = (key: unknown) => properties.find((property) => property.key === key)?.label ?? String(key);
    const placeOf = (id: unknown): Place | undefined => {
        const current = latest.current ?? board;
        if (typeof id === 'string' && id in current) return id as Place;

        return (Object.keys(current) as Place[]).find((place) => current[place].includes(String(id)));
    };
    const describe = useRef({ t, labelOf, placeOf });
    describe.current = { t, labelOf, placeOf };
    const [plugins] = useState(() => announcements(describe, t));
    const dragging = dragged !== null;
    // The last arrow key of a keyboard drag; none during a drag by pointer, even if an arrow key is pressed.
    const arrow = useRef<string | null>(null);
    const byKeyboard = useRef(false);
    const accepts =
        (place: Place) =>
        ({ id, type }: Draggable) => {
            if (type !== 'property') return false;
            if (!arrow.current) return true;

            const from = describe.current.placeOf(id);

            return !!from && !!keyboardMoves[from][arrow.current]?.includes(place);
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

        const { available: _available, ...layout } = dropped;
        if (!samePlaces(boardOf(keys, layout), boardOf(keys, value))) onChange(layout);
    };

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
                        <div className="grid grid-cols-2 gap-2 sm:gap-3">
                            {(['left', 'right'] as const).map((area) => (
                                <Zone key={area} id={area} label={t(placeNames[area])} accept={accepts(area)}>
                                    <Chips
                                        keys={board[area]}
                                        place={area}
                                        properties={properties}
                                        accept={accepts}
                                        hold={hold}
                                    />
                                </Zone>
                            ))}
                        </div>
                        <Zone id="wide" label={t('layout.wide')} accept={accepts('wide')}>
                            <Chips
                                keys={board.wide}
                                place="wide"
                                properties={properties}
                                accept={accepts}
                                hold={hold}
                            />
                        </Zone>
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
    return (Object.keys(a) as Place[]).every(
        (place) => a[place].length === b[place].length && a[place].every((key, index) => b[place][index] === key),
    );
}

/** What dnd-kit tells screen readers, by the names of the properties and of the places, in the page's language. */
function announcements(
    describe: {
        current: { t: Translate; labelOf: (key: unknown) => string; placeOf: (id: unknown) => Place | undefined };
    },
    t: Translate,
) {
    const placeName = (id: unknown) => {
        const place = describe.current.placeOf(id);

        return place ? describe.current.t(placeNames[place]) : '';
    };

    return (defaults: Plugins) => [
        ...defaults,
        Accessibility.configure({
            screenReaderInstructions: { draggable: t('layout.instructions') },
            announcements: {
                dragstart: ({ operation: { source } }: DragStartEvent) =>
                    source
                        ? describe.current.t('layout.picked_up', { name: describe.current.labelOf(source.id) })
                        : undefined,
                dragover: ({ operation: { source, target } }: DragOverEvent) =>
                    source && target && source.id !== target.id
                        ? describe.current.t('layout.moved', {
                              name: describe.current.labelOf(source.id),
                              area: placeName(target.id),
                          })
                        : undefined,
                dragend: ({ operation: { source }, canceled }: DragEndEvent) => {
                    if (!source) return;
                    const name = describe.current.labelOf(source.id);

                    return canceled
                        ? describe.current.t('layout.canceled', { name })
                        : describe.current.t('layout.dropped', { name, area: placeName(source.id) });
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
}: {
    keys: string[];
    place: Place;
    properties: LayoutProperty[];
    accept: (place: Place) => Accept;
    hold: Hold | null;
}) {
    return keys.map((key, index) => {
        const property = properties.find((candidate) => candidate.key === key);

        return (
            property && (
                <Chip key={key} property={property} index={index} place={place} accept={accept(place)} hold={hold} />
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
}: {
    property: LayoutProperty;
    index: number;
    place: Place;
    accept: Accept;
    hold: Hold | null;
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
    // sizes the dragged row to the placeholder it leaves in the list, which shows the drop position as a dashed outline.
    // As the row widens or narrows, dnd-kit keeps the pointer at the same fraction of it; the offset keeps the chip
    // where the pointer took hold of it. Only the dragged row uses it: the placeholder is a copy of the row.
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
            </div>
        </li>
    );
}
