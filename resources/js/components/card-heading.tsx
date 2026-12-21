import { Badge } from '@/components/ui/badge';
import { useTranslation } from '@/lib/i18n';
import { renderHeader, untitled, type Values } from '@/lib/item-header';
import { cn } from '@/lib/utils';
import type { TypeHeader } from '@/types';

/**
 * What names an item or an entity at the top of its card: its title and subtitle, from its type's header, or
 * “Untitled book” when no template is usable. `badge` shows beside the title.
 */
export function CardHeading({
    singular,
    header,
    values,
    badge,
}: {
    singular: string;
    header: TypeHeader;
    values: Values;
    badge?: string;
}) {
    const t = useTranslation();
    const rendered = renderHeader(header.templates, values);

    return (
        <div
            className={cn(
                'flex min-w-0 gap-0.5 break-words whitespace-pre-wrap',
                header.subtitle_position === 'above' ? 'flex-col-reverse' : 'flex-col',
            )}
        >
            <div className="flex flex-wrap items-center gap-2">
                <h2 className={cn('min-w-0 text-base font-semibold', !rendered && 'text-muted-foreground italic')}>
                    {rendered?.title ?? untitled(singular, t)}
                </h2>
                {badge && <Badge variant="secondary">{badge}</Badge>}
            </div>
            {rendered?.subtitle && <p className="text-muted-foreground text-sm">{rendered.subtitle}</p>}
        </div>
    );
}
