import { useMemo } from 'react';

import { entityTypes as family } from '@/components/types/type-family';
import { TypesPage } from '@/components/types/types-page';
import { appLayout } from '@/layouts/page-layouts';
import type { DateUses, EntityType } from '@/types';

type Props = {
    entityTypes: EntityType[];
    /** How many entities have a value for each property, by property id; properties without any are left out. */
    propertyEntityCounts: Record<string, number>;
    /** How many entities have several others for each property, the same way. */
    severalValuesEntityCounts: Record<string, number>;
    /** How many entities associate a value with one of each property, the same way. */
    linkValueEntityCounts: Record<string, number>;
    /** How precise the dates of the entities are, by property id; properties without any are left out. */
    dateEntityCounts: Record<string, DateUses[]>;
    /** How many images each gallery has, by property id; properties without any are left out. */
    galleryImageCounts: Record<string, number>;
    /** The names of the item types with a property that links to each type, by entity type id. */
    linkedItemTypes: Record<string, string[]>;
    /** Those of the other entity types, the same way. */
    linkedEntityTypes: Record<string, string[]>;
    /**
     * The names of the item types and of the other entity types that show each property of the types, in their header or
     * on their cards, by its id.
     */
    showingTypes: Record<string, string[]>;
    /** How many entities of each type have an image, by type id; types without any are left out. */
    imageCounts: Record<string, number>;
};

export default function EntityTypes({
    entityTypes,
    propertyEntityCounts,
    severalValuesEntityCounts,
    linkValueEntityCounts,
    dateEntityCounts,
    galleryImageCounts,
    linkedItemTypes,
    linkedEntityTypes,
    showingTypes,
    imageCounts,
}: Props) {
    // The shared components take a layout as areas: an entity's card has a single one, the list.
    const types = useMemo(
        () =>
            entityTypes.map((type) => ({
                ...type,
                layout: type.layout && { areas: { list: type.layout.list }, fields: type.layout.fields },
            })),
        [entityTypes],
    );

    const links = {
        entityTypes,
        severalValuesCounts: severalValuesEntityCounts,
        linkValueCounts: linkValueEntityCounts,
        dateUses: dateEntityCounts,
        imageCounts: galleryImageCounts,
    };

    return (
        <TypesPage
            family={{ ...family, links, showingTypes }}
            types={types}
            valueCounts={propertyEntityCounts}
            linkedItemTypes={linkedItemTypes}
            linkedEntityTypes={linkedEntityTypes}
            imageCounts={imageCounts}
        />
    );
}

EntityTypes.layout = appLayout;
