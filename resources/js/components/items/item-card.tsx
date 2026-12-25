import { CheckIcon, CopyIcon, PencilIcon, PlusIcon, Trash2Icon } from 'lucide-react';
import { Fragment } from 'react';

import { HistoryButton } from '@/components/activity-log/history-button';
import { CardHeading } from '@/components/card-heading';
import { ItemImage } from '@/components/items/item-image';
import { Button } from '@/components/ui/button';
import { Card } from '@/components/ui/card';
import { ShownValue } from '@/components/shown-value';
import { useTranslation } from '@/lib/i18n';
import type { ShownImage } from '@/lib/images';
import type { CardValues, TitleValues } from '@/lib/item-header';
import { cardAreas } from '@/lib/item-layout';
import { cn } from '@/lib/utils';
import type { TypeHeader, ItemAreas, ItemType } from '@/types';

/** An item of My collection: its card's content, then its actions. */
export function ItemCard({
    titleValues,
    values,
    image,
    itemType,
    hideType,
    name,
    selecting,
    onEdit,
    onCopy,
    onShowHistory,
    onDelete,
}: {
    /** Its values as its title and subtitle show them, with the entities it links to alone. */
    titleValues: TitleValues;
    /** Its values as the rest of the card shows them, with those associated with its entities too. */
    values: CardValues;
    image: ShownImage | null;
    itemType: ItemType;
    /** On the page of its type, which already says it. */
    hideType?: boolean;
    /** Its title, which tells some of its buttons from those of the other cards. */
    name: string;
    /** While the user selects items: whether this one is, with the button that changes it in place of the last two. */
    selecting?: { selected: boolean; onToggle: () => void };
    onEdit: () => void;
    onCopy: () => void;
    onShowHistory: () => void;
    onDelete: () => void;
}) {
    const t = useTranslation();

    return (
        <li>
            <Card className={cn('gap-0 py-0', selecting?.selected && 'border-primary ring-primary ring-1')}>
                <ItemCardContent
                    singular={itemType.singular}
                    header={itemType.header}
                    areas={itemType.layout}
                    labels={new Map(itemType.properties.map(({ id, label }) => [id, label]))}
                    titleValues={titleValues}
                    values={values}
                    image={image}
                    hideType={hideType}
                />
                <div
                    className={cn(
                        'flex flex-wrap items-center gap-1 border-t px-3 py-2',
                        // The longer button then stays beside the others on most phones, in French too.
                        selecting && 'max-sm:gap-0.5 max-sm:*:gap-1.5 max-sm:*:px-1.5',
                    )}
                >
                    <Button variant="ghost" size="sm" onClick={onEdit}>
                        <PencilIcon />
                        {t('common.edit')}
                    </Button>
                    <Button variant="ghost" size="sm" onClick={onCopy}>
                        <CopyIcon />
                        {t('common.copy')}
                    </Button>
                    {selecting ? (
                        <Button
                            variant={selecting.selected ? 'default' : 'outline'}
                            size="sm"
                            className="ml-auto"
                            aria-pressed={selecting.selected}
                            onClick={selecting.onToggle}
                        >
                            {selecting.selected ? <CheckIcon /> : <PlusIcon />}
                            {t(selecting.selected ? 'selection.selected' : 'selection.select')}
                            <span className="sr-only">{name}</span>
                        </Button>
                    ) : (
                        <div className="ml-auto flex">
                            <HistoryButton name={name} onClick={onShowHistory} />
                            <Button
                                variant="ghost"
                                size="icon"
                                aria-label={t('common.delete')}
                                onClick={onDelete}
                                className="text-muted-foreground hover:text-destructive size-8"
                            >
                                <Trash2Icon />
                            </Button>
                        </div>
                    )}
                </div>
            </Card>
        </li>
    );
}

/**
 * What a card shows of an item, in My collection and in the Layout step's preview: its image at the left and, at the
 * right, its title and subtitle from its type's header, its type as a badge unless `hideType`, then the properties its
 * type's layout places, those with a value. The left and right columns sit side by side, then the wide area across the
 * card; on a narrow card, they stack. An empty area takes no space. Properties are referenced by the keys of `labels`,
 * `titleValues` and `values`.
 */
export function ItemCardContent({
    singular,
    header,
    areas,
    labels,
    titleValues,
    values,
    image,
    hideType,
}: {
    singular: string;
    header: TypeHeader;
    areas: ItemAreas | null;
    labels: Map<string, string>;
    titleValues: TitleValues;
    values: CardValues;
    image?: ShownImage | null;
    hideType?: boolean;
}) {
    const shown = cardAreas(areas, values);
    const columns = [shown.left, shown.right].filter((keys) => keys.length > 0);

    return (
        <div className="@container p-5">
            <div className="flex items-start gap-4 @sm:gap-5">
                <ItemImage image={image} />
                <div className="@container flex min-w-0 flex-1 flex-col gap-4">
                    <CardHeading
                        singular={singular}
                        header={header}
                        values={titleValues}
                        badge={hideType ? undefined : singular}
                    />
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
                                            <dd className="break-words whitespace-pre-line">
                                                <ShownValue value={values[key]} />
                                            </dd>
                                        </Fragment>
                                    ))}
                                </dl>
                            ))}
                        </div>
                    )}
                    {shown.wide.length > 0 && (
                        <dl className="flex flex-col gap-3 text-sm">
                            {shown.wide.map((key) => (
                                <div key={key} className="flex flex-col gap-1">
                                    <dt className="text-muted-foreground">{labels.get(key)}</dt>
                                    <dd className="break-words whitespace-pre-line">
                                        <ShownValue value={values[key]} />
                                    </dd>
                                </div>
                            ))}
                        </dl>
                    )}
                </div>
            </div>
        </div>
    );
}
