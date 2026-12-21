import { PencilIcon, Trash2Icon } from 'lucide-react';
import { Fragment } from 'react';

import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card } from '@/components/ui/card';
import { type Translate, useTranslation } from '@/lib/i18n';
import { renderHeader, untitled, type Values } from '@/lib/item-header';
import { cardAreas } from '@/lib/item-layout';
import { cn } from '@/lib/utils';
import type { Item, ItemHeader, ItemLayout, ItemType } from '@/types';

function shown(value: Values[string], t: Translate): string {
    if (typeof value === 'boolean') return t(value ? 'common.yes' : 'common.no');

    return String(value);
}

/** An item of My collection: its card's content, then its actions. */
export function ItemCard({
    item,
    itemType,
    onEdit,
    onDelete,
}: {
    item: Item;
    itemType: ItemType;
    onEdit: () => void;
    onDelete: () => void;
}) {
    const t = useTranslation();

    return (
        <li>
            <Card className="gap-0 py-0">
                <ItemCardContent
                    singular={itemType.singular}
                    header={itemType.header}
                    layout={itemType.layout}
                    labels={new Map(itemType.properties.map(({ id, label }) => [id, label]))}
                    values={item.values}
                />
                <div className="flex flex-wrap items-center gap-1 border-t px-3 py-2">
                    <Button variant="ghost" size="sm" onClick={onEdit}>
                        <PencilIcon />
                        {t('common.edit')}
                    </Button>
                    <Button
                        variant="ghost"
                        size="icon"
                        aria-label={t('common.delete')}
                        onClick={onDelete}
                        className="text-muted-foreground hover:text-destructive ml-auto size-8"
                    >
                        <Trash2Icon />
                    </Button>
                </div>
            </Card>
        </li>
    );
}

/**
 * What a card shows of an item, in My collection and in the Layout step's preview: its title and subtitle from its
 * type's header, its type as a badge, then the properties its type's layout places, those with a value. The left and
 * right columns sit side by side, then the wide area across the card; on a narrow card, they stack. An empty area
 * takes no space. Properties are referenced by the keys of `labels` and `values`.
 */
export function ItemCardContent({
    singular,
    header,
    layout,
    labels,
    values,
}: {
    singular: string;
    header: ItemHeader;
    layout: ItemLayout | null;
    labels: Map<string, string>;
    values: Values;
}) {
    const t = useTranslation();
    const rendered = renderHeader(header.templates, values);
    const areas = cardAreas(layout, values);
    const columns = [areas.left, areas.right].filter((keys) => keys.length > 0);

    return (
        <div className="@container flex flex-col gap-4 p-5">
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
                    <Badge variant="secondary">{singular}</Badge>
                </div>
                {rendered?.subtitle && <p className="text-muted-foreground text-sm">{rendered.subtitle}</p>}
            </div>
            {columns.length > 0 && (
                <div className={cn('grid gap-x-6 gap-y-1.5', columns.length === 2 && '@sm:grid-cols-2')}>
                    {columns.map((keys) => (
                        <dl
                            key={keys[0]}
                            className="grid grid-cols-[auto_minmax(0,1fr)] content-start gap-x-6 gap-y-1.5 text-sm"
                        >
                            {keys.map((key) => (
                                <Fragment key={key}>
                                    <dt className="text-muted-foreground">{labels.get(key)}</dt>
                                    <dd className="break-words whitespace-pre-line">{shown(values[key], t)}</dd>
                                </Fragment>
                            ))}
                        </dl>
                    ))}
                </div>
            )}
            {areas.wide.length > 0 && (
                <dl className="flex flex-col gap-3 text-sm">
                    {areas.wide.map((key) => (
                        <div key={key} className="flex flex-col gap-1">
                            <dt className="text-muted-foreground">{labels.get(key)}</dt>
                            <dd className="break-words whitespace-pre-line">{shown(values[key], t)}</dd>
                        </div>
                    ))}
                </dl>
            )}
        </div>
    );
}
