import { PencilIcon, Trash2Icon } from 'lucide-react';
import { Fragment } from 'react';

import { titleOf } from '@/components/items/item-title';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card } from '@/components/ui/card';
import { type Translate, useTranslation } from '@/lib/i18n';
import { otherProperties, renderHeader } from '@/lib/item-header';
import { cn } from '@/lib/utils';
import type { Item, ItemType, ItemValue } from '@/types';

function shown(value: ItemValue, t: Translate): string {
    if (typeof value === 'boolean') return t(value ? 'common.yes' : 'common.no');

    return String(value);
}

/**
 * An item: its title and subtitle from its type's header, its type as a badge, then its other properties with a value,
 * one per line with their label.
 */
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
    const { templates, subtitle_position } = itemType.header;
    const rendered = renderHeader(templates, item.values);
    const others = otherProperties(
        itemType.properties.map(({ id }) => id),
        templates,
        item.values,
        rendered,
    );
    const labels = new Map(itemType.properties.map(({ id, label }) => [id, label]));

    return (
        <li>
            <Card className="gap-0 py-0">
                <div className="flex flex-col gap-4 p-5">
                    <div
                        className={cn(
                            'flex min-w-0 gap-0.5 break-words whitespace-pre-wrap',
                            subtitle_position === 'above' ? 'flex-col-reverse' : 'flex-col',
                        )}
                    >
                        <div className="flex flex-wrap items-center gap-2">
                            <h2
                                className={cn(
                                    'min-w-0 text-base font-semibold',
                                    !rendered && 'text-muted-foreground italic',
                                )}
                            >
                                {titleOf(itemType, rendered, t)}
                            </h2>
                            <Badge variant="secondary">{itemType.singular}</Badge>
                        </div>
                        {rendered?.subtitle && <p className="text-muted-foreground text-sm">{rendered.subtitle}</p>}
                    </div>
                    {others.length > 0 && (
                        <dl className="grid grid-cols-[auto_minmax(0,1fr)] gap-x-6 gap-y-1.5 text-sm">
                            {others.map((id) => (
                                <Fragment key={id}>
                                    <dt className="text-muted-foreground">{labels.get(id)}</dt>
                                    <dd className="break-words whitespace-pre-line">{shown(item.values[id], t)}</dd>
                                </Fragment>
                            ))}
                        </dl>
                    )}
                </div>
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
