import { GripVerticalIcon } from 'lucide-react';

import { useTranslation } from '@/lib/i18n';
import { cn } from '@/lib/utils';

/**
 * The grip that drags a card or a row to reorder it, greyed out while there is nothing to reorder. `label` names it
 * when it does more than reorder, like moving a property between the areas of a card.
 */
export function DragHandle({
    ref,
    disabled,
    label,
    className,
}: {
    ref: (element: Element | null) => void;
    disabled: boolean;
    label?: string;
    className?: string;
}) {
    const t = useTranslation();

    return (
        <button
            ref={ref}
            type="button"
            aria-label={label ?? t('common.reorder')}
            disabled={disabled}
            className={cn(
                'text-muted-foreground hover:text-foreground focus-visible:ring-ring/50 cursor-grab touch-none rounded-md p-1.5 outline-none focus-visible:ring-[3px] active:cursor-grabbing',
                'disabled:hover:text-muted-foreground disabled:cursor-default disabled:opacity-40',
                className,
            )}
        >
            <GripVerticalIcon className="size-4" />
        </button>
    );
}
