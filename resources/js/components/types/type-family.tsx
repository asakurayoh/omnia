import { createContext, type ReactNode, useContext } from 'react';

import { EntityCardContent } from '@/components/entities/entity-card';
import { ItemCardContent } from '@/components/items/item-card';
import type { TranslationKey } from '@/lib/i18n';
import type { CardValues, TitleValues } from '@/lib/item-header';
import { labelsById } from '@/lib/item-links';
import { type Areas, emptyAreas, type Layout, type LayoutProperty } from '@/lib/item-layout';
import { entityExamples, type Examples, itemExamples } from '@/lib/sample-values';
import type {
    DateUses,
    EntityType,
    Property,
    SharedProperty,
    SortTitle,
    TypeDefinition,
    TypeHeader,
    TypeRule,
} from '@/types';

/** An item type or an entity type as the shared components edit it, its layout with named areas. */
export type ManagedType = TypeDefinition & {
    id: string;
    properties: Property[];
    header: TypeHeader;
    sort_title: SortTitle;
    layout: Layout | null;
    validation: TypeRule[] | null;
    /** How many items have this type, for an item type; how many entities, for an entity type. */
    items_count?: number;
    entities_count?: number;
};

/** What a card of the Layout step's preview shows. */
type CardContent = {
    singular: string;
    header: TypeHeader;
    areas: Areas;
    properties: LayoutProperty[];
    /** What the title and the subtitle show. */
    titleValues: TitleValues;
    values: CardValues;
};

export type PropertyLinks = {
    /** With what can be shown of their entities, among their properties. */
    entityTypes: Pick<EntityType, 'id' | 'plural' | 'gender' | 'properties'>[];
    /**
     * How many items, or entities, have several entities or items for each property, by property id; properties without
     * any are left out.
     */
    severalValuesCounts: Record<string, number>;
    /**
     * How many items of each type are linked to through each property, by property id then by type id: the property has
     * to keep these types.
     */
    linkedTypeCounts?: Record<string, Record<string, number>>;
    /** How many items of the other types lose a link when each item type is deleted, by its id. */
    losingLinkCounts?: Record<string, number>;
    /** How many associate a value with an entity of each property, the same way. */
    linkValueCounts: Record<string, number>;
    /** How many images each gallery has, the same way. */
    imageCounts: Record<string, number>;
    /** How precise their dates for each property are, or those associated with its entities, the same way. */
    dateUses: Record<string, DateUses[]>;
};

/** What item types can share. */
export type Sharing = {
    properties: SharedProperty[];
    /** Every item type, as saved, to tell those that use a shared property. */
    itemTypes: ManagedType[];
};

/** What sets item types and entity types apart in the components they share. */
export type TypeFamily = {
    /** Where the texts that name an item or an entity are in the dictionaries. */
    texts: 'item_types' | 'entity_types';
    /** The address of their page and, under it, of their requests. */
    path: string;
    /** The areas of a card in the Layout step, by row, from top to bottom. */
    areas: { name: string; label: TranslationKey }[][];
    /**
     * Where each arrow key may take a property during a keyboard drag, by the list it is in, Available properties
     * included.
     */
    moves: Record<string, Partial<Record<string, string[]>>>;
    emptyLayout: () => Layout;
    /** The layout as the server takes it. */
    layoutField: (layout: Layout) => object;
    examples: Examples;
    card: (content: CardContent) => ReactNode;
    /** Whether each type says if what it describes can have an image and a page; an item always can. */
    recordOptions: boolean;
    /** What properties can link to, from the page of the types. */
    links?: PropertyLinks;
    /** The properties that several types can use, from the page of the item types; entity types share none. */
    sharing?: Sharing;
    /**
     * The names of the other types, of items or of entities, that show each property, in their header or on their cards,
     * by its id, from the page of the entity types; those that none shows are left out.
     */
    showingTypes?: Record<string, string[]>;
};

export const itemTypes: TypeFamily = {
    texts: 'item_types',
    path: '/item-types',
    areas: [
        [
            { name: 'left', label: 'layout.left' },
            { name: 'right', label: 'layout.right' },
        ],
        [{ name: 'wide', label: 'layout.wide' }],
    ],
    // Up and down within a list, then to the list above or below it; left and right between the two columns.
    moves: {
        available: { ArrowDown: ['left', 'right'] },
        left: { ArrowUp: ['left', 'available'], ArrowDown: ['left', 'wide'], ArrowRight: ['right'] },
        right: { ArrowUp: ['right', 'available'], ArrowDown: ['right', 'wide'], ArrowLeft: ['left'] },
        wide: { ArrowUp: ['wide', 'left', 'right'], ArrowDown: ['wide'] },
    },
    emptyLayout: () => ({ areas: emptyAreas(), fields: {} }),
    layoutField: ({ areas, fields }) => ({ ...areas, fields }),
    examples: itemExamples,
    recordOptions: false,
    card: ({ singular, header, areas: { left, right, wide }, properties, titleValues, values }) => (
        <ItemCardContent
            singular={singular}
            header={header}
            areas={{ left, right, wide }}
            labels={labelsById(properties.map((property) => ({ ...property, id: property.key })))}
            titleValues={titleValues}
            values={values}
        />
    ),
};

export const entityTypes: TypeFamily = {
    texts: 'entity_types',
    path: '/entity-types',
    areas: [[{ name: 'list', label: 'layout.card' }]],
    moves: {
        available: { ArrowDown: ['list'] },
        list: { ArrowUp: ['list', 'available'], ArrowDown: ['list'] },
    },
    emptyLayout: () => ({ areas: { list: [] }, fields: {} }),
    layoutField: ({ areas: { list }, fields }) => ({ list, fields }),
    examples: entityExamples,
    recordOptions: true,
    card: ({ areas: { list }, ...content }) => <EntityCardContent {...content} layout={list} />,
};

const TypeFamilyContext = createContext(itemTypes);

/** The family of the types that the components inside edit. */
export const TypeFamilyProvider = TypeFamilyContext.Provider;

export function useTypeFamily(): TypeFamily {
    return useContext(TypeFamilyContext);
}
