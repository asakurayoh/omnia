import { CardHeading } from '@/components/card-heading';
import { ShownValue } from '@/components/shown-value';
import type { CardValues, TitleValues } from '@/lib/item-header';
import { type LayoutProperty, shownProperties } from '@/lib/item-layout';
import { cn } from '@/lib/utils';
import type { TypeHeader } from '@/types';

/**
 * What a card shows of an entity: its title and subtitle from its type's header, then the properties its type's layout
 * lists, those with a value, in the list's order. A long text and a gallery go under their label, the others beside
 * theirs. Without a
 * badge for its type, since a page shows a single one. Properties are referenced by the keys of `titleValues` and
 * `values`.
 */
export function EntityCardContent({
    singular,
    header,
    layout,
    properties,
    titleValues,
    values,
}: {
    singular: string;
    header: TypeHeader;
    layout: string[];
    properties: LayoutProperty[];
    titleValues: TitleValues;
    values: CardValues;
}) {
    return (
        <div className="flex flex-col gap-4 p-5">
            <CardHeading singular={singular} header={header} values={titleValues} />
            <EntityProperties layout={layout} properties={properties} values={values} />
        </div>
    );
}

/** The properties of the `layout` with a value, on a card or on the page of the entity; nothing without any. */
export function EntityProperties({
    layout,
    properties,
    values,
    name,
    large,
    className,
}: {
    layout: string[];
    properties: Pick<LayoutProperty, 'key' | 'label' | 'kind'>[];
    values: CardValues;
    /** The title of the entity, under the images of its galleries once they open larger; those of an example don't. */
    name?: string;
    /** On the page of the entity, which shows every image of a gallery, larger. */
    large?: boolean;
    className?: string;
}) {
    const shown = shownProperties(layout, values).flatMap(
        (key) => properties.find((property) => property.key === key) ?? [],
    );
    if (shown.length === 0) return null;

    return (
        <dl className={cn('grid grid-cols-[auto_minmax(0,1fr)] gap-x-6 gap-y-1.5 text-sm', className)}>
            {shown.map(({ key, label, kind }) => (
                <div
                    key={key}
                    className={
                        kind === 'long_text' || kind === 'gallery'
                            ? 'col-span-2 flex flex-col gap-1 not-first:mt-1.5 not-last:mb-1.5'
                            : 'contents'
                    }
                >
                    <dt className="text-muted-foreground">{label}</dt>
                    <dd className="break-words whitespace-pre-line">
                        <ShownValue value={values[key]} label={label} name={name} large={large} />
                    </dd>
                </div>
            ))}
        </dl>
    );
}
