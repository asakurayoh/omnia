import { itemTypes as family } from '@/components/types/type-family';
import { TypesPage } from '@/components/types/types-page';
import type { EntityType, ItemType } from '@/types';

type Props = {
    itemTypes: ItemType[];
    /** How many items have a value for each property, by property id; properties without any are left out. */
    propertyItemCounts: Record<string, number>;
    /** How many items have several entities for each property, by property id; properties without any are left out. */
    severalValuesItemCounts: Record<string, number>;
    /** What the properties can link to, in the administrator's order. */
    entityTypes: Omit<EntityType, 'properties'>[];
};

export default function ItemTypes({ itemTypes, propertyItemCounts, severalValuesItemCounts, entityTypes }: Props) {
    const links = { entityTypes, severalValuesCounts: severalValuesItemCounts };

    return <TypesPage family={{ ...family, links }} types={itemTypes} valueCounts={propertyItemCounts} />;
}
