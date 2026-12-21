import { useMemo } from 'react';

import { entityTypes as family } from '@/components/types/type-family';
import { TypesPage } from '@/components/types/types-page';
import type { EntityType } from '@/types';

type Props = {
    entityTypes: EntityType[];
    /** How many entities have a value for each property, by property id; properties without any are left out. */
    propertyEntityCounts: Record<string, number>;
};

export default function EntityTypes({ entityTypes, propertyEntityCounts }: Props) {
    // The shared components take a layout as areas: an entity's card has a single one, the list.
    const types = useMemo(
        () => entityTypes.map((type) => ({ ...type, layout: type.layout && { list: type.layout } })),
        [entityTypes],
    );

    return <TypesPage family={family} types={types} valueCounts={propertyEntityCounts} />;
}
