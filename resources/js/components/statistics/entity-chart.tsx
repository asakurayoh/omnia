import { usePage } from '@inertiajs/react';
import { useEffect, useId, useRef, useState } from 'react';

import { type LoadingStatus, ShowMoreButton } from '@/components/show-more-button';
import { ChartCard, HorizontalBars } from '@/components/statistics/charts';
import { entityName } from '@/lib/entity-links';
import { fetchJson } from '@/lib/fetch-json';
import { useTranslation } from '@/lib/i18n';
import { pathOf } from '@/lib/navigation';
import type { EntityType, FrequentEntities, PropertyChart } from '@/types';

type Props = {
    chart: PropertyChart & { kind: 'entity' };
    /** That of the entities, to name those without a title. */
    entityType: EntityType | undefined;
    className?: string;
};

/** The entities that the most items use through a property, then the next ones, a few at a time. */
export function EntityChart({ chart, entityType, className }: Props) {
    const t = useTranslation();
    const titleId = useId();
    const path = pathOf(usePage().url);
    const [{ entities, has_more }, setLoaded] = useState<FrequentEntities>(chart);
    const [status, setStatus] = useState<LoadingStatus>('loaded');
    const request = useRef<AbortController>(undefined);
    const list = useRef<HTMLDivElement>(null);

    useEffect(() => () => request.current?.abort(), []);

    const showMore = async () => {
        const controller = new AbortController();
        request.current = controller;
        setStatus('loading');
        try {
            const next = await fetchJson<FrequentEntities>(
                `${path}/properties/${chart.id}/entities?offset=${entities.length}`,
                controller.signal,
            );
            // The button that had the focus goes away with the last ones.
            if (!next.has_more) list.current?.focus({ preventScroll: true });
            setLoaded({ ...next, entities: [...entities, ...next.entities] });
            setStatus('loaded');
        } catch {
            if (!controller.signal.aborted) setStatus('failed');
        }
    };

    return (
        <ChartCard title={chart.label} titleId={titleId} note={t('statistics.most_frequent')} className={className}>
            <div ref={list} tabIndex={-1} role="group" aria-labelledby={titleId} className="outline-none">
                <HorizontalBars
                    bars={entities.map(({ id, title, count }, index) => ({
                        // An item saved in the meantime can move an entity to the next ones: it's then there twice.
                        key: `${index}-${id}`,
                        label: entityName(entityType, title, t),
                        count,
                    }))}
                />
            </div>
            {status === 'failed' && (
                <p role="alert" className="text-destructive text-sm">
                    {t('statistics.load_failed')}
                </p>
            )}
            {has_more && (
                <ShowMoreButton
                    status={status}
                    onClick={() => void showMore()}
                    describedBy={titleId}
                    className="self-start"
                />
            )}
        </ChartCard>
    );
}
