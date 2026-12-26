import { ChevronRightIcon } from 'lucide-react';

import { CardHeading } from '@/components/card-heading';
import { RecordLink } from '@/components/record-link';
import { Card } from '@/components/ui/card';
import type { EntityLinks } from '@/hooks/use-entity-links';
import { entityPage } from '@/lib/entity-links';
import type { Entity, EntityType } from '@/types';

/** `entities`, already in the order of their types, under the name of each: a row leads to its entity's page, if any. */
export function LinkedEntityList({
    entities,
    entityTypes,
    links,
}: {
    entities: Entity[];
    entityTypes: EntityType[];
    links: EntityLinks;
}) {
    const groups = entityTypes
        .map((type) => ({ type, rows: entities.filter((entity) => entity.entity_type_id === type.id) }))
        .filter(({ rows }) => rows.length > 0);

    return groups.map(({ type, rows }) => (
        <section key={type.id} className="flex flex-col gap-2">
            <h3 className="text-muted-foreground text-sm break-words">{type.plural}</h3>
            <Card className="gap-0 overflow-hidden py-0">
                <ul className="divide-y">
                    {rows.map((entity) => (
                        <li key={entity.id}>
                            <Row entity={entity} type={type} links={links} />
                        </li>
                    ))}
                </ul>
            </Card>
        </section>
    ));
}

function Row({ entity, type, links }: { entity: Entity; type: EntityType; links: EntityLinks }) {
    const href = entityPage(type, entity.id);
    const heading = (
        <CardHeading
            place="row"
            singular={type.singular}
            header={type.header}
            values={links.named(type.properties, entity.values)}
        />
    );
    if (!href) return <div className="px-5 py-3 text-sm">{heading}</div>;

    return (
        <RecordLink
            href={href}
            className="hover:bg-accent focus-visible:ring-ring/50 flex items-center justify-between gap-4 px-5 py-3 text-sm transition-colors outline-none focus-visible:ring-[3px] focus-visible:ring-inset"
        >
            {heading}
            <ChevronRightIcon aria-hidden className="text-muted-foreground size-4 shrink-0" />
        </RecordLink>
    );
}
