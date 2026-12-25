import { CollisionPriority } from '@dnd-kit/abstract';
import { DragDropProvider, useDroppable } from '@dnd-kit/react';
import { useSortable } from '@dnd-kit/react/sortable';
import { InfoIcon, PlusIcon, Trash2Icon } from 'lucide-react';
import { type ReactNode, useRef, useState } from 'react';

import { RemoveButton } from '@/components/types/chip-controls';
import { DragHandle } from '@/components/types/drag-handle';
import { Alert, AlertDescription } from '@/components/ui/alert';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { FieldError } from '@/components/ui/field';
import { SegmentedControl, SegmentedControlItem } from '@/components/ui/segmented-control';
import { useEscapeCancelsDrag } from '@/hooks/use-escape-cancels-drag';
import { errorsUnder } from '@/lib/field-errors';
import { useTranslation } from '@/lib/i18n';
import type { HeaderProperty } from '@/lib/item-header';
import { dropOf, keepsDrop, regroup, reorder } from '@/lib/reorder';
import { addableToLines, lineEntered, maxLines, newLine, type SortLine } from '@/lib/sort-title';
import { lowercaseName } from '@/lib/text';
import { cn } from '@/lib/utils';

/** A sort title in a form; the lines stay while the default is chosen, so that coming back finds them. */
export type SortTitleDraft = { mode: 'default' | 'custom'; lines: SortLine[] };

type Props = {
    value: SortTitleDraft;
    onChange: (value: SortTitleDraft) => void;
    /** The type's properties, in their order. */
    properties: HeaderProperty[];
    /** The type's plural name. */
    plural: string;
    /** The form's errors; those under `sort_title` are shown, each under its line. */
    errors: Partial<Record<string, string>>;
};

/** What the lists of a type are sorted by: the title then the subtitle, or lines of properties. */
export function SortTitleEditor({ value, onChange, properties, plural, errors }: Props) {
    const t = useTranslation();
    const { mode, lines } = value;

    return (
        <>
            <div className="flex flex-wrap items-center gap-3">
                <span id="sort-title-mode" className="text-sm font-medium">
                    {t('sort.by')}
                </span>
                <SegmentedControl<SortTitleDraft['mode']>
                    value={mode}
                    onValueChange={(chosen) => chosen && onChange({ ...value, mode: chosen })}
                    aria-labelledby="sort-title-mode"
                >
                    <SegmentedControlItem value="default">{t('sort_title.default')}</SegmentedControlItem>
                    <SegmentedControlItem value="custom">{t('sort_title.custom')}</SegmentedControlItem>
                </SegmentedControl>
            </div>
            {mode === 'default' ? (
                <Alert>
                    <InfoIcon />
                    <AlertDescription>{t('sort_title.default_note', { name: plural })}</AlertDescription>
                </Alert>
            ) : (
                <Lines
                    lines={lines}
                    onChange={(changed) => onChange({ ...value, lines: changed })}
                    properties={properties}
                    plural={plural}
                    errors={errorsUnder(errors as Record<string, string>, 'sort_title')}
                />
            )}
        </>
    );
}

function Lines({
    lines,
    onChange,
    properties,
    plural,
    errors,
}: {
    lines: SortLine[];
    onChange: (lines: SortLine[]) => void;
    properties: HeaderProperty[];
    plural: string;
    /** By their path under the lines, like `0.1`. */
    errors: Record<string, string>;
}) {
    const t = useTranslation();
    const list = useRef<HTMLOListElement>(null);
    /** The lines before a property is dragged, to go back to; it moves from line to line as it's dragged. */
    const [drag, setDrag] = useState<{ before: SortLine[]; property: string } | null>(null);
    const [dragging, setDragging] = useState(false);
    useEscapeCancelsDrag(dragging);
    const addable = addableToLines(lines, properties);
    const entered = drag ? lineEntered(drag.before, lines, drag.property) : undefined;
    const count = lines.reduce((sum, line) => sum + line.properties.length, 0);
    const change = (key: string, properties: string[]) =>
        onChange(lines.map((line) => (line.key === key ? { ...line, properties } : line)));

    return (
        <section className="flex flex-col gap-2.5">
            <div className="flex flex-col gap-1">
                <h3 className="font-medium">{t('sort_title.order')}</h3>
                <p className="text-muted-foreground text-sm">
                    {t('sort_title.order_description', { names: lowercaseName(plural) })}
                </p>
            </div>
            <DragDropProvider
                onDragStart={({ operation: { source } }) => {
                    setDragging(true);
                    setDrag(source?.type === 'property' ? { before: lines, property: String(source.id) } : null);
                }}
                onDragOver={(event) => {
                    if (event.operation.source?.type !== 'property') return;
                    const groups = Object.fromEntries(lines.map((line) => [line.key, line.properties]));
                    const moved = regroup(groups, (property) => property, event);
                    onChange(lines.map((line) => ({ ...line, properties: moved[line.key] })));
                }}
                onDragEnd={(event) => {
                    const { source } = event.operation;
                    setDragging(false);
                    setDrag(null);
                    if (source?.type === 'line') {
                        if (!event.canceled) onChange(reorder(lines, ({ key }) => `line-${key}`, event));
                        return;
                    }

                    const box = list.current?.getBoundingClientRect();
                    if (drag && box && !keepsDrop(dropOf(event), box)) onChange(drag.before);
                }}
            >
                {lines.length > 0 && (
                    <ol ref={list} className="divide-y rounded-xl border">
                        {lines.map((line, index) => (
                            <Line
                                key={line.key}
                                line={line}
                                index={index}
                                sortable={lines.length > 1}
                                movable={count > 1}
                                entered={entered === line.key}
                                properties={properties}
                                addable={addable}
                                error={Object.entries(errors).find(([path]) => path.split('.')[0] === `${index}`)?.[1]}
                                onChange={(changed) => change(line.key, changed)}
                                onDelete={() => onChange(lines.filter(({ key }) => key !== line.key))}
                            />
                        ))}
                    </ol>
                )}
            </DragDropProvider>
            <Button
                type="button"
                variant="outline"
                className="self-start"
                disabled={lines.length >= maxLines}
                onClick={() => onChange([...lines, newLine()])}
            >
                <PlusIcon />
                {t('sort_title.add_line')}
            </Button>
        </section>
    );
}

function Line({
    line,
    index,
    sortable,
    movable,
    entered,
    properties,
    addable,
    error,
    onChange,
    onDelete,
}: {
    line: SortLine;
    index: number;
    /** Whether there is another line. */
    sortable: boolean;
    /** Whether there is another property, on any line. */
    movable: boolean;
    /** Whether a property dragged from another line is in it. */
    entered: boolean;
    properties: HeaderProperty[];
    addable: HeaderProperty[];
    error: string | undefined;
    onChange: (properties: string[]) => void;
    onDelete: () => void;
}) {
    const t = useTranslation();
    const n = index + 1;
    const { ref, handleRef, isDragging } = useSortable({
        id: `line-${line.key}`,
        index,
        type: 'line',
        accept: 'line',
        disabled: !sortable,
    });

    return (
        <li
            ref={ref}
            aria-label={t('sort_title.line', { n })}
            className={cn(
                'bg-card first:rounded-t-xl last:rounded-b-xl',
                isDragging && 'ring-border relative z-10 rounded-xl shadow-lg ring-1',
            )}
        >
            <div className="flex items-center gap-1 py-1.5 pr-1 pl-1">
                <DragHandle ref={handleRef} disabled={!sortable} label={t('sort_title.move_line', { n })} />
                <span aria-hidden className="text-muted-foreground w-5 shrink-0 text-center text-sm tabular-nums">
                    {n}
                </span>
                <LineProperties line={line} movable={movable} entered={entered} {...{ properties, onChange }}>
                    <DropdownMenu>
                        <DropdownMenuTrigger
                            render={
                                <Button
                                    type="button"
                                    variant="ghost"
                                    size="icon"
                                    aria-label={t('sort_title.add_property', { n })}
                                    className="text-muted-foreground size-7"
                                    disabled={addable.length === 0}
                                />
                            }
                        >
                            <PlusIcon />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align="start" className="w-72">
                            {addable.map(({ key, label }) => (
                                <DropdownMenuItem key={key} onSelect={() => onChange([...line.properties, key])}>
                                    <span className="truncate">{label}</span>
                                </DropdownMenuItem>
                            ))}
                        </DropdownMenuContent>
                    </DropdownMenu>
                </LineProperties>
                <Button
                    type="button"
                    variant="ghost"
                    size="icon"
                    aria-label={t('sort_title.delete_line', { n })}
                    onClick={onDelete}
                    className="text-muted-foreground hover:text-destructive"
                >
                    <Trash2Icon />
                </Button>
            </div>
            {error && <FieldError className="px-3 pb-2">{t.message(error)}</FieldError>}
        </li>
    );
}

/** The chips of a line, which others are dropped among, or at the end of. */
function LineProperties({
    line,
    movable,
    entered,
    properties,
    onChange,
    children,
}: {
    line: SortLine;
    movable: boolean;
    entered: boolean;
    properties: HeaderProperty[];
    onChange: (properties: string[]) => void;
    children: ReactNode;
}) {
    // Under the chips' own targets, so that it only catches a drop where there is none.
    const { ref } = useDroppable({
        id: line.key,
        type: 'properties',
        accept: 'property',
        collisionPriority: CollisionPriority.Low,
    });

    return (
        <div
            ref={ref}
            className={cn(
                'flex min-h-9 min-w-0 flex-1 flex-wrap items-center gap-1.5 rounded-lg border border-transparent p-0.5',
                entered && 'border-primary',
            )}
        >
            {line.properties.length > 0 && (
                <ul className="contents">
                    {line.properties.map((key, index) => (
                        <PropertyChip
                            key={key}
                            id={key}
                            line={line.key}
                            index={index}
                            movable={movable}
                            label={properties.find((property) => property.key === key)?.label ?? key}
                            onRemove={() => onChange(line.properties.filter((other) => other !== key))}
                        />
                    ))}
                </ul>
            )}
            {children}
        </div>
    );
}

function PropertyChip({
    id,
    line,
    index,
    movable,
    label,
    onRemove,
}: {
    id: string;
    line: string;
    index: number;
    movable: boolean;
    label: string;
    onRemove: () => void;
}) {
    const t = useTranslation();
    const { ref, handleRef, isDragging } = useSortable({
        id,
        index,
        group: line,
        type: 'property',
        accept: 'property',
        disabled: !movable,
    });

    return (
        <li
            ref={ref}
            className={cn(
                'bg-card flex h-7 max-w-full items-center rounded-md border shadow-xs',
                isDragging && 'relative z-10 shadow-lg',
            )}
        >
            <DragHandle ref={handleRef} disabled={!movable} label={t('layout.move', { name: label })} className="p-1" />
            <span className="truncate px-1 text-sm font-medium">{label}</span>
            <RemoveButton name={label} onClick={onRemove} />
        </li>
    );
}
