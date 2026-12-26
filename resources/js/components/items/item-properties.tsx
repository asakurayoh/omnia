import { Fragment } from 'react';

import { ShownValue } from '@/components/shown-value';
import type { CardValues } from '@/lib/item-header';
import { cardAreas } from '@/lib/item-layout';
import { cn } from '@/lib/utils';
import type { ItemAreas } from '@/types';

/**
 * The properties that the layout of an item's type places, those with a value: the left and right columns side by side,
 * then the wide area under them. When the container is narrow, the columns stack, and their values line up. An empty
 * area takes no space, and nothing shows without any property. They are referenced by the keys of `labels` and `values`.
 */
export function ItemProperties({
    areas,
    labels,
    values,
    name,
    large,
    className,
}: {
    areas: ItemAreas | null;
    labels: Map<string, string>;
    values: CardValues;
    /** The title of the item, under the images of its galleries once they open larger; those of an example don't. */
    name?: string;
    /** On the page of the item, which shows every image of a gallery, larger. */
    large?: boolean;
    className?: string;
}) {
    const shown = cardAreas(areas, values);
    const columns = [shown.left, shown.right].filter((keys) => keys.length > 0);
    if (columns.length + shown.wide.length === 0) return null;
    const sideBySide = columns.length === 2;

    return (
        <div className={cn('flex flex-col gap-4', className)}>
            {columns.length > 0 && (
                // Stacked, the columns share the tracks of this grid, so that the longest label of both decides.
                <div
                    className={cn(
                        'grid grid-cols-[auto_minmax(0,1fr)] gap-x-6 gap-y-1.5 text-sm',
                        sideBySide && '@sm:grid-cols-2',
                    )}
                >
                    {columns.map((keys) => (
                        <dl
                            key={keys[0]}
                            className={cn(
                                'col-span-2 grid grid-cols-subgrid content-start gap-x-6 gap-y-1.5',
                                sideBySide && '@sm:col-span-1 @sm:grid-cols-[auto_minmax(0,1fr)]',
                            )}
                        >
                            {keys.map((key) => (
                                <Fragment key={key}>
                                    <dt className="text-muted-foreground">{labels.get(key)}</dt>
                                    <dd className="break-words whitespace-pre-line">
                                        <ShownValue value={values[key]} label={labels.get(key)} name={name} />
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
                                <ShownValue value={values[key]} label={labels.get(key)} name={name} large={large} />
                            </dd>
                        </div>
                    ))}
                </dl>
            )}
        </div>
    );
}
