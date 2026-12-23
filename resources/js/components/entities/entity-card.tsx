import { CardHeading } from '@/components/card-heading';
import { ShownValue } from '@/components/shown-value';
import type { CardValues, TitleValues } from '@/lib/item-header';
import { type LayoutProperty, shownProperties } from '@/lib/item-layout';
import type { TypeHeader } from '@/types';

/**
 * What a card shows of an entity: its title and subtitle from its type's header, then the properties its type's layout
 * lists, those with a value, in the list's order. A long text goes under its label, the others beside theirs. Without a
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
    const shown = shownProperties(layout, values).flatMap(
        (key) => properties.find((property) => property.key === key) ?? [],
    );

    return (
        <div className="flex flex-col gap-4 p-5">
            <CardHeading singular={singular} header={header} values={titleValues} />
            {shown.length > 0 && (
                <dl className="grid grid-cols-[auto_minmax(0,1fr)] gap-x-6 gap-y-1.5 text-sm">
                    {shown.map(({ key, label, kind }) => (
                        <div
                            key={key}
                            className={
                                kind === 'long_text' ? 'col-span-2 flex flex-col gap-1 not-first:mt-1.5' : 'contents'
                            }
                        >
                            <dt className="text-muted-foreground">{label}</dt>
                            <dd className="break-words whitespace-pre-line">
                                <ShownValue value={values[key]} />
                            </dd>
                        </div>
                    ))}
                </dl>
            )}
        </div>
    );
}
