import { Trash2Icon } from 'lucide-react';

import { Button } from '@/components/ui/button';
import { useTranslation } from '@/lib/i18n';
import { cn } from '@/lib/utils';

/** The icon that deletes what a card, a row or a page shows; `label` names it where the others don't tell which. */
export function DeleteButton({
    label,
    className,
    onClick,
}: {
    label?: string;
    className?: string;
    onClick: () => void;
}) {
    const t = useTranslation();

    return (
        <Button
            variant="ghost"
            size="icon"
            aria-label={label ?? t('common.delete')}
            onClick={onClick}
            className={cn('text-muted-foreground hover:text-destructive size-8', className)}
        >
            <Trash2Icon />
        </Button>
    );
}
