import { XIcon } from 'lucide-react';
import type { ComponentProps } from 'react';

import { Button } from '@/components/ui/button';
import { useTranslation } from '@/lib/i18n';

type Props = {
    /** What the filter keeps, like “Year: 2018”. */
    label: string;
} & Pick<ComponentProps<typeof Button>, 'onClick' | 'render'>;

/** A filter that applies, with a cross that removes it: `onClick` or `render`, a link, says how. */
export function FilterChip({ label, ...cross }: Props) {
    const t = useTranslation();

    return (
        <span className="bg-secondary text-secondary-foreground flex h-8 max-w-full min-w-0 items-center gap-1 rounded-md pr-1 pl-3 text-sm">
            <span className="truncate">{label}</span>
            <Button
                variant="ghost"
                size="icon"
                className="size-6"
                aria-label={t('filters.remove', { name: label })}
                {...cross}
            >
                <XIcon />
            </Button>
        </span>
    );
}
