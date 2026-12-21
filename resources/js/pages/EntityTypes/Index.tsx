import { useMemo } from 'react';

import { entityTypes as family } from '@/components/types/type-family';
import { TypesPage } from '@/components/types/types-page';
import type { EntityType } from '@/types';

export default function EntityTypes({ entityTypes }: { entityTypes: EntityType[] }) {
    // The shared components take a layout as areas: an entity's card has a single one, the list.
    const types = useMemo(
        () => entityTypes.map((type) => ({ ...type, layout: type.layout && { list: type.layout } })),
        [entityTypes],
    );

    return <TypesPage family={family} types={types} />;
}
