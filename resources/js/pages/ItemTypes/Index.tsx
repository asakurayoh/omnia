import { useMemo } from 'react';

import { SharedProperties } from '@/components/types/shared-properties';
import { itemTypes as family } from '@/components/types/type-family';
import { TypesPage } from '@/components/types/types-page';
import { appLayout } from '@/layouts/page-layouts';
import { editableLayout } from '@/lib/item-layout';
import { useTranslation } from '@/lib/i18n';
import { linksOnlyTo, typesLinkingOnlyTo } from '@/lib/item-links';
import { typesUsing } from '@/lib/shared-properties';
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
    /** How many items of each type are linked to through each property, by property id then by type id. */
    linkedTypeItemCounts: Record<string, Record<string, number>>;
    /** How many items of the other types lose a link when each type is deleted, by its id. */
    losingLinkCounts: Record<string, number>;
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
    linkedTypeItemCounts,
    losingLinkCounts,
    entityTypes,
    sharedProperties,
}: Props) {
    const t = useTranslation();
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
        linkedTypeCounts: linkedTypeItemCounts,
        losingLinkCounts,
    };

    /** Why each type can't be deleted: a property would no longer link to any item. */
    const refusals = Object.fromEntries(
        itemTypes.flatMap(({ id }): [string, string][] => {
            const names = typesLinkingOnlyTo(itemTypes, id).map(({ plural }) => plural);
            if (names.length > 0) return [[id, t('errors.item_type_in_use', { names: t.list(names) })]];
            // One that only this type uses goes with it.
            const shared = sharedProperties.find(
                (property) => linksOnlyTo(property, id) && typesUsing(itemTypes, property.id).length === 0,
            );

            return shared ? [[id, t('errors.item_type_in_shared_property', { names: shared.label })]] : [];
        }),
    );

    const sharing = { properties: sharedProperties, itemTypes: types };

    return (
        <TypesPage
            family={{ ...family, links, sharing }}
            types={types}
            valueCounts={propertyItemCounts}
            refusals={refusals}
        >
            <SharedProperties />
        </TypesPage>
    );
}

ItemTypes.layout = appLayout;
