import { useMemo } from 'react';

import { SharedProperties } from '@/components/types/shared-properties';
import { itemTypes as family } from '@/components/types/type-family';
import { TypesPage } from '@/components/types/types-page';
import { appLayout } from '@/layouts/page-layouts';
import { editableLayout } from '@/lib/item-layout';
import type { DateUses, EntityType, ItemType, SharedProperty } from '@/types';

type Props = {
    itemTypes: ItemType[];
    /** How many items have a value for each property, by property id; properties without any are left out. */
    propertyItemCounts: Record<string, number>;
    /** How many items have several entities for each property, by property id; properties without any are left out. */
    severalValuesItemCounts: Record<string, number>;
    /** How many items associate a value with an entity of each property, the same way. */
    linkValueItemCounts: Record<string, number>;
    /** How precise the dates of the items are, by property id; properties without any are left out. */
    dateItemCounts: Record<string, DateUses[]>;
    /** How many images each gallery has, by property id; properties without any are left out. */
    galleryImageCounts: Record<string, number>;
    /** What the properties can link to, with its properties, in the administrator's order. */
    entityTypes: EntityType[];
    /** The properties defined once, for any type to use. */
    sharedProperties: SharedProperty[];
};

export default function ItemTypes({
    itemTypes,
    propertyItemCounts,
    severalValuesItemCounts,
    linkValueItemCounts,
    dateItemCounts,
    galleryImageCounts,
    entityTypes,
    sharedProperties,
}: Props) {
    const types = useMemo(
        () => itemTypes.map((type) => ({ ...type, layout: type.layout && editableLayout(type.layout) })),
        [itemTypes],
    );
    const links = {
        entityTypes,
        severalValuesCounts: severalValuesItemCounts,
        linkValueCounts: linkValueItemCounts,
        dateUses: dateItemCounts,
        imageCounts: galleryImageCounts,
    };

    const sharing = { properties: sharedProperties, itemTypes: types };

    return (
        <TypesPage family={{ ...family, links, sharing }} types={types} valueCounts={propertyItemCounts}>
            <SharedProperties />
        </TypesPage>
    );
}

ItemTypes.layout = appLayout;
