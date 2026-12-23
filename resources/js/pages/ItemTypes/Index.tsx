import { useMemo } from 'react';

import { itemTypes as family } from '@/components/types/type-family';
import { TypesPage } from '@/components/types/types-page';
import { editableLayout } from '@/lib/item-layout';
import type { EntityType, ItemType } from '@/types';

type Props = {
    itemTypes: ItemType[];
    /** How many items have a value for each property, by property id; properties without any are left out. */
    propertyItemCounts: Record<string, number>;
    /** How many items have several entities for each property, by property id; properties without any are left out. */
    severalValuesItemCounts: Record<string, number>;
    /** How many items associate a value with an entity of each property, the same way. */
    linkValueItemCounts: Record<string, number>;
    /** What the properties can link to, with its properties, in the administrator's order. */
    entityTypes: EntityType[];
};

export default function ItemTypes({
    itemTypes,
    propertyItemCounts,
    severalValuesItemCounts,
    linkValueItemCounts,
    entityTypes,
}: Props) {
    const types = useMemo(
        () => itemTypes.map((type) => ({ ...type, layout: type.layout && editableLayout(type.layout) })),
        [itemTypes],
    );
    const links = { entityTypes, severalValuesCounts: severalValuesItemCounts, linkValueCounts: linkValueItemCounts };

    return <TypesPage family={{ ...family, links }} types={types} valueCounts={propertyItemCounts} />;
}
