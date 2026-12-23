import { fitsHeader } from '@/lib/item-header';
import type { EntityType, Property, PropertyDraft } from '@/types';

type LinkingProperty = { kind: Property['kind']; entity_type_id?: string | null };

/** What can be shown of the entities a property links to, in the order of their type; nothing for another kind. */
export type FieldChoices = (property: LinkingProperty) => Property[];

/** Those of the entity types: the properties that fit a header, but for links, since fields go one level deep only. */
export function fieldChoices(entityTypes: Pick<EntityType, 'id' | 'properties'>[] = []): FieldChoices {
    const byType = new Map(
        entityTypes.map(({ id, properties }) => [id, properties.filter(({ kind }) => fitsField(kind))]),
    );

    return ({ kind, entity_type_id }) => (kind === 'entity' && byType.get(entity_type_id ?? '')) || [];
}

function fitsField(kind: Property['kind']): boolean {
    return fitsHeader(kind) && kind !== 'entity';
}

/**
 * The saved properties of an entity type that saving `drafts` would take out of the headers and the cards of the item
 * types which show them, those with names in `itemTypes`: deleted, or of a kind that no longer fits.
 */
export function fieldsLeavingItemTypes(
    saved: Property[],
    drafts: PropertyDraft[],
    itemTypes: Record<string, string[]>,
): Property[] {
    return saved.filter(({ id }) => {
        const draft = drafts.find((draft) => draft.id === id);

        return (itemTypes[id] ?? []).length > 0 && !(draft && fitsField(draft.kind));
    });
}
