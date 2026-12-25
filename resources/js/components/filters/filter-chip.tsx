import { XIcon } from 'lucide-react';
import type { ComponentProps, ReactNode } from 'react';

import { Button } from '@/components/ui/button';
import { useTranslation } from '@/lib/i18n';
import { cn } from '@/lib/utils';

type Props = {
    /** What the filter keeps, like “Year: 2018”. */
    label: string;
} & Pick<ComponentProps<typeof Button>, 'onClick' | 'render'>;

/** A filter that applies, with a cross that removes it: `onClick` or `render`, a link, says how. */
export function FilterChip({ label, ...cross }: Props) {
    const t = useTranslation();

    return (
        <FilterLabel label={label} className="pr-1">
            <Button
                variant="ghost"
                size="icon"
                className="size-6"
                aria-label={t('filters.remove', { name: label })}
                {...cross}
            >
                <XIcon />
            </Button>
        </FilterLabel>
    );
}

/** The same without a cross, for a filter that is only named. */
export function FilterLabel({
    label,
    className,
    children,
}: Pick<Props, 'label'> & { className?: string; children?: ReactNode }) {
    return (
        <span
            className={cn(
                'bg-secondary text-secondary-foreground flex h-8 max-w-full min-w-0 items-center gap-1 rounded-md px-3 text-sm',
                className,
            )}
        >
            <span className="truncate">{label}</span>
            {children}
        </span>
    );
}
