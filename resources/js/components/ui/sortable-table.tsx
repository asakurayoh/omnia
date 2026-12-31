import { closestCenter, DndContext, type DragEndEvent, PointerSensor, useSensor, useSensors } from '@dnd-kit/core';
import { arrayMove, SortableContext, useSortable, verticalListSortingStrategy } from '@dnd-kit/sortable';
import { ArrowDownIcon, ArrowUpIcon, GripVerticalIcon } from 'lucide-react';
import { createContext, useContext, useId, useState } from 'react';

import { Button } from '@/components/ui/button';
import { Actions, Table, type TableProps, TableRow, type TableRowProps } from '@/components/ui/table';
import { useTranslate } from '@/i18n';

interface Props extends Pick<TableProps, 'label' | 'columns'> {
    /** The name of a row tells screen readers which one moves. */
    rows: readonly { key: string; name: string; cells: TableProps['rows'][number]['cells'] }[];
    /** Receives the keys in their new order. */
    onReorder: (keys: string[]) => void;
}

/** A `Table` whose rows change their order, with a handle to drag and two buttons. */
export function SortableTable({ label, columns, rows, onReorder }: Props) {
    const t = useTranslate();
    const id = useId();
    const [moved, setMoved] = useState<string | null>(null);
    const sensors = useSensors(useSensor(PointerSensor, { activationConstraint: { distance: 4 } }));
    const keys = rows.map(({ key }) => key);
    const position = rows.findIndex(({ key }) => key === moved);

    const move = (key: string, to: number) => {
        const from = keys.indexOf(key);
        if (from < 0 || to < 0 || to >= keys.length || from === to) return;

        setMoved(key);
        onReorder(arrayMove(keys, from, to));
    };

    if (rows.length < 2) return <Table label={label} columns={columns} rows={rows} />;

    return (
        <div className="flex flex-col gap-3">
            <p className="text-sm text-muted-foreground">
                {t('To change the order, drag a handle or press an arrow.')}
            </p>
            <DndContext
                id={id}
                sensors={sensors}
                collisionDetection={closestCenter}
                modifiers={[({ transform }) => ({ ...transform, x: 0 })]}
                accessibility={{ announcements: silent, screenReaderInstructions: { draggable: '' } }}
                onDragEnd={({ active, over }: DragEndEvent) =>
                    over && move(String(active.id), keys.indexOf(String(over.id)))
                }
            >
                <SortableContext items={keys} strategy={verticalListSortingStrategy}>
                    <Table
                        label={label}
                        columns={[t('Order'), ...columns]}
                        rows={rows.map(({ key, name, cells }, index) => ({
                            key,
                            cells: [
                                <Actions>
                                    <Handle />
                                    {/* `disabled` would take the focus away at the end of the list. */}
                                    <Button
                                        variant="ghost"
                                        size="icon"
                                        aria-label={t('Move :name up', { name })}
                                        aria-disabled={index === 0}
                                        onClick={() => move(key, index - 1)}
                                    >
                                        <ArrowUpIcon aria-hidden="true" />
                                    </Button>
                                    <Button
                                        variant="ghost"
                                        size="icon"
                                        aria-label={t('Move :name down', { name })}
                                        aria-disabled={index === rows.length - 1}
                                        onClick={() => move(key, index + 1)}
                                    >
                                        <ArrowDownIcon aria-hidden="true" />
                                    </Button>
                                </Actions>,
                                ...cells,
                            ],
                        }))}
                        row={SortableRow}
                    />
                </SortableContext>
            </DndContext>
            <p role="status" className="sr-only">
                {position >= 0 &&
                    t(':name: position :position of :count', {
                        name: rows[position].name,
                        position: position + 1,
                        count: rows.length,
                    })}
            </p>
        </div>
    );
}

/** The table announces the moves itself, with the buttons too. */
const silent = {
    onDragStart: () => undefined,
    onDragOver: () => undefined,
    onDragEnd: () => undefined,
    onDragCancel: () => undefined,
};

type Sortable = ReturnType<typeof useSortable>;

const HandleContext = createContext<Pick<Sortable, 'listeners' | 'setActivatorNodeRef'> | null>(null);

function SortableRow(props: TableRowProps) {
    const { listeners, setActivatorNodeRef, setNodeRef, transform, transition, isDragging } = useSortable({
        id: props['data-key'],
    });

    return (
        <HandleContext value={{ listeners, setActivatorNodeRef }}>
            <TableRow
                {...props}
                ref={setNodeRef}
                style={{ transform: transform ? `translateY(${transform.y}px)` : undefined, transition }}
                className={isDragging ? 'relative z-10 bg-card shadow-lg' : undefined}
            />
        </HandleContext>
    );
}

/** Only for a mouse or a finger: the buttons do the same for anyone else. */
function Handle() {
    const handle = useContext(HandleContext);

    return (
        <span
            {...handle?.listeners}
            ref={handle?.setActivatorNodeRef}
            aria-hidden="true"
            className="flex min-h-11 min-w-[44px] cursor-grab touch-none items-center justify-center rounded-md hover:bg-foreground/5 active:cursor-grabbing lg:min-h-9 lg:min-w-9"
        >
            <GripVerticalIcon className="size-4" />
        </span>
    );
}
