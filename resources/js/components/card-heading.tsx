import { EntityHrefContext, EntityLink } from '@/components/entities/entity-link';
import { HeaderText } from '@/components/header-text';
import { RecordLink } from '@/components/record-link';
import { Badge } from '@/components/ui/badge';
import { useTranslation } from '@/lib/i18n';
import { renderHeader, type TitleValues, untitled } from '@/lib/item-header';
import { cn } from '@/lib/utils';
import type { TypeHeader } from '@/types';

/**
 * What names an item or an entity at the top of its card: its title and subtitle, from its type's header, or “Untitled
 * book” when no template is usable. `badge` shows beside the title. `place` can also be a table's row, where it's
 * smaller and no heading, the tile of a grid, or the page of the item or the entity, whose main heading it is. With
 * `href`, the whole title is a link to that page.
 */
export function CardHeading({
    singular,
    header,
    values,
    badge,
    place = 'card',
    href,
    linkClassName,
}: {
    singular: string;
    header: TypeHeader;
    values: TitleValues;
    badge?: string;
    place?: 'card' | 'row' | 'tile' | 'page';
    href?: string;
    /** The link of a tile, which covers it all rather than underline the title. */
    linkClassName?: string;
}) {
    const t = useTranslation();
    const Title = ({ card: 'h2', row: 'span', tile: 'h2', page: 'h1' } as const)[place];
    const rendered = renderHeader(header.templates, values);
    const title = rendered ? <HeaderText segments={rendered.title} /> : untitled(singular, t);

    return (
        <div
            className={cn(
                'flex min-w-0 gap-0.5 whitespace-pre-wrap',
                // In a row, a long word breaks rather than widens the table, which would push the actions out.
                place === 'row' || place === 'tile' ? 'wrap-anywhere' : 'break-words',
                header.subtitle_position === 'above' ? 'flex-col-reverse' : 'flex-col',
            )}
        >
            <div className="flex flex-wrap items-center gap-2">
                <Title
                    className={cn(
                        'min-w-0',
                        {
                            card: 'text-base font-semibold',
                            row: 'font-medium',
                            tile: 'text-sm font-semibold',
                            page: 'text-2xl font-semibold',
                        }[place],
                        !rendered && 'text-muted-foreground italic',
                    )}
                >
                    {href && place === 'tile' ? (
                        <RecordLink href={href} className={linkClassName}>
                            {title}
                        </RecordLink>
                    ) : href ? (
                        <EntityLink solid href={href}>
                            {/* A link can't hold those of the entities in the title. */}
                            <EntityHrefContext value={() => undefined}>{title}</EntityHrefContext>
                        </EntityLink>
                    ) : (
                        title
                    )}
                </Title>
                {badge && <Badge variant="secondary">{badge}</Badge>}
            </div>
            {rendered && rendered.subtitle.length > 0 && (
                <p className={cn('text-muted-foreground', place !== 'page' && 'text-sm')}>
                    <HeaderText segments={rendered.subtitle} />
                </p>
            )}
        </div>
    );
}
