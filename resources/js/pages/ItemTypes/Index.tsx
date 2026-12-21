import { itemTypes as family } from '@/components/types/type-family';
import { TypesPage } from '@/components/types/types-page';
import type { ItemType } from '@/types';

type Props = {
    itemTypes: ItemType[];
    /** How many items have a value for each property, by property id; properties without any are left out. */
    propertyItemCounts: Record<string, number>;
};

export default function ItemTypes({ itemTypes, propertyItemCounts }: Props) {
    return <TypesPage family={family} types={itemTypes} valueCounts={propertyItemCounts} />;
}
