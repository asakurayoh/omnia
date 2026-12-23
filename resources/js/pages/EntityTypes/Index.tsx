import { useMemo } from 'react';

import { entityTypes as family } from '@/components/types/type-family';
import { TypesPage } from '@/components/types/types-page';
import type { EntityType } from '@/types';

type Props = {
    entityTypes: EntityType[];
    /** How many entities have a value for each property, by property id; properties without any are left out. */
    propertyEntityCounts: Record<string, number>;
    /** The names of the item types with a property that links to each type, by entity type id. */
    linkedItemTypes: Record<string, string[]>;
    /**
     * The names of the item types that show each property of the types, in their header or on their cards, by its id.
     */
    fieldItemTypes: Record<string, string[]>;
    /** How many entities of each type have an image, by type id; types without any are left out. */
    imageCounts: Record<string, number>;
};

export default function EntityTypes({
    entityTypes,
    propertyEntityCounts,
    linkedItemTypes,
    fieldItemTypes,
    imageCounts,
}: Props) {
    // The shared components take a layout as areas: an entity's card has a single one, the list. It shows no entity.
    const types = useMemo(
        () =>
            entityTypes.map((type) => ({
                ...type,
                layout: type.layout && { areas: { list: type.layout }, fields: {} },
            })),
        [entityTypes],
    );

    return (
        <TypesPage
            family={{ ...family, fieldItemTypes }}
            types={types}
            valueCounts={propertyEntityCounts}
            linkedItemTypes={linkedItemTypes}
            imageCounts={imageCounts}
        />
    );
}
