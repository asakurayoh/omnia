import { move } from '@dnd-kit/helpers';
import { DragDropProvider } from '@dnd-kit/react';
import { useSortable } from '@dnd-kit/react/sortable';
import {
    ArrowDownAZIcon,
    ChevronDownIcon,
    LayoutDashboardIcon,
    ListChecksIcon,
    PanelTopIcon,
    PencilIcon,
    PlusIcon,
    ShapesIcon,
    SlidersHorizontalIcon,
} from 'lucide-react';

import { DeleteButton } from '@/components/delete-button';
import { type ManagedType, useTypeFamily } from '@/components/types/type-family';
import { DragHandle } from '@/components/types/drag-handle';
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
export function TypeInitial({ type, className }: { type: Pick<ManagedType, 'slug' | 'plural'>; className: string }) {
    return (
        <span
            aria-hidden
            className={cn('flex shrink-0 items-center justify-center font-semibold', tint(type.slug), className)}
        >
            {type.plural.charAt(0).toUpperCase()}
        </span>
    );
}

type Actions = {
    onEdit: (type: ManagedType) => void;
    onEditProperties: (type: ManagedType) => void;
    onEditHeader: (type: ManagedType) => void;
    onEditSortTitle: (type: ManagedType) => void;
    onEditLayout: (type: ManagedType) => void;
    onDelete: (type: ManagedType) => void;
};

/**
 * The types as cards, in their order, which a card's handle changes by dragging. A last box, which doesn't move,
 * adds a type.
 */
export function TypeGrid({
    types,
    onReorder,
    onCreate,
    ...actions
}: { types: ManagedType[]; onReorder: (types: ManagedType[]) => void; onCreate: () => void } & Actions) {
    const t = useTranslation();
    const { texts } = useTypeFamily();

    return (
        <DragDropProvider onDragEnd={(event) => !event.canceled && onReorder(move(types, event))}>
            <ul className="grid gap-4 sm:grid-cols-2">
                {types.map((type, index) => (
                    <TypeCard key={type.id} type={type} index={index} sortable={types.length > 1} {...actions} />
                ))}
                <li>
                    <button
                        type="button"
                        onClick={onCreate}
                        className="text-muted-foreground hover:border-foreground/30 hover:text-foreground focus-visible:ring-ring/50 flex h-full min-h-32 w-full flex-col items-center justify-center gap-2 rounded-xl border border-dashed p-5 text-sm font-medium transition-colors outline-none focus-visible:ring-[3px]"
                    >
                        <PlusIcon className="size-5" />
                        {t(`${texts}.new`)}
                    </button>
                </li>
            </ul>
        </DragDropProvider>
    );
}

function TypeCard({
    type,
    index,
    sortable,
    onEdit,
    onEditProperties,
    onEditHeader,
    onEditSortTitle,
    onEditLayout,
    onDelete,
}: { type: ManagedType; index: number; sortable: boolean } & Actions) {
    const t = useTranslation();
    const { ref, handleRef, isDragging } = useSortable({ id: type.id, index, disabled: !sortable });
    const count = type.properties.length;

    return (
        <li ref={ref} className={cn(isDragging && 'relative z-10')}>
            <Card
                className={cn(
                    'hover:border-foreground/20 h-full gap-0 py-0 transition-[border-color,box-shadow] hover:shadow-md',
                    isDragging && 'shadow-lg',
                )}
            >
                <div className="flex flex-1 items-center gap-4 py-5 pr-3 pl-5">
                    <TypeInitial type={type} className="size-11 rounded-xl text-lg" />
                    <div className="flex min-w-0 flex-col gap-0.5">
                        <h2 className="truncate text-base font-semibold">{type.plural}</h2>
                        <p className="text-muted-foreground text-sm">
                            {t(count === 1 ? 'types.property_count_one' : 'types.property_count_other', {
                                count,
                            })}
                        </p>
                    </div>
                    <DragHandle ref={handleRef} disabled={!sortable} className="ml-auto self-start" />
                </div>
                <div className="flex flex-wrap items-center gap-1 border-t px-3 py-2">
                    <Button variant="ghost" size="sm" onClick={() => onEdit(type)}>
                        <PencilIcon />
                        {t('common.edit')}
                    </Button>
                    <DropdownMenu>
                        <DropdownMenuTrigger render={<Button variant="ghost" size="sm" />}>
                            <SlidersHorizontalIcon />
                            {t('types.configure')}
                            <ChevronDownIcon data-icon="inline-end" />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align="start" className="w-48">
                            <DropdownMenuItem onSelect={() => onEditProperties(type)}>
                                <ListChecksIcon />
                                {t('types.properties')}
                            </DropdownMenuItem>
                            <DropdownMenuItem onSelect={() => onEditHeader(type)}>
                                <PanelTopIcon />
                                {t('types.header')}
                            </DropdownMenuItem>
                            <DropdownMenuItem onSelect={() => onEditSortTitle(type)}>
                                <ArrowDownAZIcon />
                                {t('types.sort_title')}
                            </DropdownMenuItem>
                            <DropdownMenuItem onSelect={() => onEditLayout(type)}>
                                <LayoutDashboardIcon />
                                {t('types.layout')}
                            </DropdownMenuItem>
                        </DropdownMenuContent>
                    </DropdownMenu>
                    <DeleteButton onClick={() => onDelete(type)} className="ml-auto" />
                </div>
            </Card>
        </li>
    );
}

export function TypesEmpty({ onCreate }: { onCreate: () => void }) {
    const t = useTranslation();
    const { texts } = useTypeFamily();

    return (
        <EmptyState icon={ShapesIcon} title={t(`${texts}.empty_title`)} description={t(`${texts}.empty_description`)}>
            <Button onClick={onCreate}>
                <PlusIcon />
                {t(`${texts}.create_first`)}
            </Button>
        </EmptyState>
    );
}
