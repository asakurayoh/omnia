import { Link, usePage } from '@inertiajs/react';
import { CheckIcon, CopyIcon, Maximize2Icon, PencilIcon, PlusIcon } from 'lucide-react';

import { HistoryButton } from '@/components/activity-log/history-button';
import { CardHeading } from '@/components/card-heading';
import { DeleteButton } from '@/components/delete-button';
import { ItemImage } from '@/components/items/item-image';
import { ItemProperties } from '@/components/items/item-properties';
import { Button } from '@/components/ui/button';
import { Card } from '@/components/ui/card';
import { useTranslation } from '@/lib/i18n';
import type { ShownImage } from '@/lib/images';
import type { CardValues, TitleValues } from '@/lib/item-header';
import { cn } from '@/lib/utils';
import { rememberList } from '@/lib/way-back';
import type { TypeHeader, ItemAreas, ItemType } from '@/types';

/** An item of My collection: its card's content, then its actions. */
export function ItemCard({
    path,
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
    /** The address of its page. */
    path: string;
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
    /** While the user selects items: whether this one is, with the button that changes it in place of the last three. */
    selecting?: { selected: boolean; onToggle: () => void };
    onEdit: () => void;
    onCopy: () => void;
    onShowHistory: () => void;
    onDelete: () => void;
}) {
    const t = useTranslation();
    const { url } = usePage();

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
                        // Every button then stays on one row on most phones, in French too.
                        selecting
                            ? 'max-sm:gap-0.5 max-sm:*:gap-1.5 max-sm:*:px-1.5'
                            : 'max-sm:gap-0 max-sm:[&>button]:px-2',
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
                            <Button
                                variant="ghost"
                                size="icon"
                                aria-label={t('items.open_name', { name })}
                                render={<Link href={path} onClick={() => rememberList(path, url)} />}
                                className="text-muted-foreground size-8"
                            >
                                <Maximize2Icon />
                            </Button>
                            <HistoryButton name={name} onClick={onShowHistory} />
                            <DeleteButton onClick={onDelete} />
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
 * type's layout places (`ItemProperties`). Properties are referenced by the keys of `labels`, `titleValues` and `values`.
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
                    <ItemProperties areas={areas} labels={labels} values={values} />
                </div>
            </div>
        </div>
    );
}
