import { move } from '@dnd-kit/helpers';
import { DragDropProvider } from '@dnd-kit/react';
import { useSortable } from '@dnd-kit/react/sortable';
import {
    ChevronDownIcon,
    LayoutDashboardIcon,
    ListChecksIcon,
    PanelTopIcon,
    PencilIcon,
    PlusIcon,
    ShapesIcon,
    SlidersHorizontalIcon,
    Trash2Icon,
} from 'lucide-react';

import { DragHandle } from '@/components/item-types/drag-handle';
import { EmptyState } from '@/components/empty-state';
import { Button } from '@/components/ui/button';
import { Card } from '@/components/ui/card';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { useTranslation } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { ItemType } from '@/types';

const tints = [
    'bg-chart-1/15 text-chart-1',
    'bg-chart-2/15 text-chart-2',
    'bg-chart-3/15 text-chart-3 dark:text-chart-3',
    'bg-chart-4/20 text-chart-4',
    'bg-chart-5/15 text-chart-5',
];

/** The same type keeps the same color, whatever its place in the list. */
function tint(slug: string): string {
    let hash = 0;
    for (let index = 0; index < slug.length; index++) hash += slug.charCodeAt(index);

    return tints[hash % tints.length];
}

/** The type's initial on its color; `className` gives its size. */
export function ItemTypeInitial({ itemType, className }: { itemType: ItemType; className: string }) {
    return (
        <span
            aria-hidden
            className={cn('flex shrink-0 items-center justify-center font-semibold', tint(itemType.slug), className)}
        >
            {itemType.plural.charAt(0).toUpperCase()}
        </span>
    );
}

type Actions = {
    onEdit: (itemType: ItemType) => void;
    onEditProperties: (itemType: ItemType) => void;
    onEditHeader: (itemType: ItemType) => void;
    onEditLayout: (itemType: ItemType) => void;
    onDelete: (itemType: ItemType) => void;
};

/**
 * The item types as cards, in their order, which a card's handle changes by dragging. A last box, which doesn't move,
 * adds a type.
 */
export function ItemTypeGrid({
    itemTypes,
    onReorder,
    onCreate,
    ...actions
}: { itemTypes: ItemType[]; onReorder: (itemTypes: ItemType[]) => void; onCreate: () => void } & Actions) {
    const t = useTranslation();

    return (
        <DragDropProvider onDragEnd={(event) => !event.canceled && onReorder(move(itemTypes, event))}>
            <ul className="grid gap-4 sm:grid-cols-2">
                {itemTypes.map((itemType, index) => (
                    <ItemTypeCard
                        key={itemType.id}
                        itemType={itemType}
                        index={index}
                        sortable={itemTypes.length > 1}
                        {...actions}
                    />
                ))}
                <li>
                    <button
                        type="button"
                        onClick={onCreate}
                        className="text-muted-foreground hover:border-foreground/30 hover:text-foreground focus-visible:ring-ring/50 flex h-full min-h-32 w-full flex-col items-center justify-center gap-2 rounded-xl border border-dashed p-5 text-sm font-medium transition-colors outline-none focus-visible:ring-[3px]"
                    >
                        <PlusIcon className="size-5" />
                        {t('item_types.new')}
                    </button>
                </li>
            </ul>
        </DragDropProvider>
    );
}

function ItemTypeCard({
    itemType,
    index,
    sortable,
    onEdit,
    onEditProperties,
    onEditHeader,
    onEditLayout,
    onDelete,
}: { itemType: ItemType; index: number; sortable: boolean } & Actions) {
    const t = useTranslation();
    const { ref, handleRef, isDragging } = useSortable({ id: itemType.id, index, disabled: !sortable });
    const count = itemType.properties.length;

    return (
        <li ref={ref} className={cn(isDragging && 'relative z-10')}>
            <Card
                className={cn(
                    'hover:border-foreground/20 h-full gap-0 py-0 transition-[border-color,box-shadow] hover:shadow-md',
                    isDragging && 'shadow-lg',
                )}
            >
                <div className="flex flex-1 items-center gap-4 py-5 pr-3 pl-5">
                    <ItemTypeInitial itemType={itemType} className="size-11 rounded-xl text-lg" />
                    <div className="flex min-w-0 flex-col gap-0.5">
                        <h2 className="truncate text-base font-semibold">{itemType.plural}</h2>
                        <p className="text-muted-foreground text-sm">
                            {t(count === 1 ? 'item_types.property_count_one' : 'item_types.property_count_other', {
                                count,
                            })}
                        </p>
                    </div>
                    <DragHandle ref={handleRef} disabled={!sortable} className="ml-auto self-start" />
                </div>
                <div className="flex flex-wrap items-center gap-1 border-t px-3 py-2">
                    <Button variant="ghost" size="sm" onClick={() => onEdit(itemType)}>
                        <PencilIcon />
                        {t('common.edit')}
                    </Button>
                    <DropdownMenu>
                        <DropdownMenuTrigger render={<Button variant="ghost" size="sm" />}>
                            <SlidersHorizontalIcon />
                            {t('item_types.configure')}
                            <ChevronDownIcon data-icon="inline-end" />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align="start" className="w-48">
                            <DropdownMenuItem onSelect={() => onEditProperties(itemType)}>
                                <ListChecksIcon />
                                {t('item_types.properties')}
                            </DropdownMenuItem>
                            <DropdownMenuItem onSelect={() => onEditHeader(itemType)}>
                                <PanelTopIcon />
                                {t('item_types.header')}
                            </DropdownMenuItem>
                            <DropdownMenuItem onSelect={() => onEditLayout(itemType)}>
                                <LayoutDashboardIcon />
                                {t('item_types.layout')}
                            </DropdownMenuItem>
                        </DropdownMenuContent>
                    </DropdownMenu>
                    <Button
                        variant="ghost"
                        size="icon"
                        aria-label={t('common.delete')}
                        onClick={() => onDelete(itemType)}
                        className="text-muted-foreground hover:text-destructive ml-auto size-8"
                    >
                        <Trash2Icon />
                    </Button>
                </div>
            </Card>
        </li>
    );
}

export function ItemTypesEmpty({ onCreate }: { onCreate: () => void }) {
    const t = useTranslation();

    return (
        <EmptyState
            icon={ShapesIcon}
            title={t('item_types.empty_title')}
            description={t('item_types.empty_description')}
        >
            <Button onClick={onCreate}>
                <PlusIcon />
                {t('item_types.create_first')}
            </Button>
        </EmptyState>
    );
}
