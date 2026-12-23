import { createContext, type ReactNode, useContext } from 'react';

import { EntityCardContent } from '@/components/entities/entity-card';
import { ItemCardContent } from '@/components/items/item-card';
import type { TranslationKey } from '@/lib/i18n';
import type { TitleValues, Values } from '@/lib/item-header';
import { type Areas, emptyLayout, type LayoutProperty } from '@/lib/item-layout';
import { entityExamples, type Examples, itemExamples } from '@/lib/sample-values';
import type { EntityType, Property, TypeDefinition, TypeHeader } from '@/types';

/** An item type or an entity type as the shared components edit it, its layout as named areas. */
export type ManagedType = TypeDefinition & {
    id: string;
    properties: Property[];
    header: TypeHeader;
    layout: Areas | null;
    /** How many items have this type, for an item type; how many entities, for an entity type. */
    items_count?: number;
    entities_count?: number;
};

/** What a card of the Layout step's preview shows. */
type CardContent = {
    singular: string;
    header: TypeHeader;
    layout: Areas;
    properties: LayoutProperty[];
    /** What the title and the subtitle show. */
    titleValues: TitleValues;
    values: Values;
};

export type PropertyLinks = {
    /** With what can be shown of their entities, among their properties. */
    entityTypes: Pick<EntityType, 'id' | 'plural' | 'gender' | 'properties'>[];
    /** How many items have several entities for each property, by property id; properties without any are left out. */
    severalValuesCounts: Record<string, number>;
    /** How many items associate a value with an entity of each property, the same way. */
    linkValueCounts: Record<string, number>;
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
    emptyLayout: () => Areas;
    /** The layout as the server takes it. */
    layoutField: (layout: Areas) => Areas | string[];
    examples: Examples;
    card: (content: CardContent) => ReactNode;
    /** Whether each type says if what it describes can have an image; an item always can. */
    imageOption: boolean;
    /** What properties can link to, from the page of the item types; those of entity types link to nothing. */
    links?: PropertyLinks;
    /**
     * The names of the item types whose header shows each property, by its id, from the page of the entity types; those
     * that no header shows are left out.
     */
    fieldItemTypes?: Record<string, string[]>;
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
    emptyLayout,
    layoutField: (layout) => layout,
    examples: itemExamples,
    imageOption: false,
    card: ({ singular, header, layout: { left, right, wide }, properties, titleValues, values }) => (
        <ItemCardContent
            singular={singular}
            header={header}
            layout={{ left, right, wide }}
            labels={new Map(properties.map(({ key, label }) => [key, label]))}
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
    emptyLayout: () => ({ list: [] }),
    layoutField: ({ list }) => list,
    examples: entityExamples,
    imageOption: true,
    card: ({ layout: { list }, titleValues: _titleValues, ...content }) => (
        <EntityCardContent {...content} layout={list} />
    ),
};

const TypeFamilyContext = createContext(itemTypes);

/** The family of the types that the components inside edit. */
export const TypeFamilyProvider = TypeFamilyContext.Provider;

export function useTypeFamily(): TypeFamily {
    return useContext(TypeFamilyContext);
}
