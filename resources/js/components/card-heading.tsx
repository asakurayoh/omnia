import { HeaderText } from '@/components/header-text';
import { Badge } from '@/components/ui/badge';
import { useTranslation } from '@/lib/i18n';
import { renderHeader, type TitleValues, untitled } from '@/lib/item-header';
import { cn } from '@/lib/utils';
import type { TypeHeader } from '@/types';

/**
 * What names an item or an entity at the top of its card: its title and subtitle, from its type's header, or
 * “Untitled book” when no template is usable. `badge` shows beside the title. `inRow` makes it the text of a table's row
 * instead: smaller, and no heading.
 */
export function CardHeading({
    singular,
    header,
    values,
    badge,
    inRow,
}: {
    singular: string;
    header: TypeHeader;
    values: TitleValues;
    badge?: string;
    inRow?: boolean;
}) {
    const t = useTranslation();
    const Title = inRow ? 'span' : 'h2';
    const rendered = renderHeader(header.templates, values);

    return (
        <div
            className={cn(
                'flex min-w-0 gap-0.5 whitespace-pre-wrap',
                // In a row, a long word breaks rather than widens the table, which would push the actions out.
                inRow ? 'wrap-anywhere' : 'break-words',
                header.subtitle_position === 'above' ? 'flex-col-reverse' : 'flex-col',
            )}
        >
            <div className="flex flex-wrap items-center gap-2">
                <Title
                    className={cn(
                        'min-w-0',
                        inRow ? 'font-medium' : 'text-base font-semibold',
                        !rendered && 'text-muted-foreground italic',
                    )}
                >
                    {rendered ? <HeaderText segments={rendered.title} /> : untitled(singular, t)}
                </Title>
                {badge && <Badge variant="secondary">{badge}</Badge>}
            </div>
            {rendered && rendered.subtitle.length > 0 && (
                <p className="text-muted-foreground text-sm">
                    <HeaderText segments={rendered.subtitle} />
                </p>
            )}
        </div>
    );
}
