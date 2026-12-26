import { Head, router, usePage } from '@inertiajs/react';
import { ChartNoAxesColumnIcon } from 'lucide-react';
import { useState } from 'react';

import { ChoiceSelect } from '@/components/choice-select';
import { EmptyState } from '@/components/empty-state';
import { AddItemButton, ItemDialog } from '@/components/items/add-item';
import { NoItemTypes } from '@/components/items/no-item-types';
import { AddedCard } from '@/components/statistics/added-card';
import { ChartCard, HorizontalBars, PartsBar } from '@/components/statistics/charts';
import { EntityChart } from '@/components/statistics/entity-chart';
import type { ValuesDialogTarget } from '@/components/values-dialog';
import { useEntityLinks } from '@/hooks/use-entity-links';
import { appLayout } from '@/layouts/page-layouts';
import { useTranslation } from '@/lib/i18n';
import { isTab, statisticsLinks } from '@/lib/navigation';
import { rangeLabel, totalOf } from '@/lib/statistics';
import type { AddedStatistics, EntityType, ItemType, PropertyChart, SharedProps } from '@/types';

type Props = {
    /** The type whose statistics the page shows, or `null` for every item. */
    itemTypeId: string | null;
    /** Every item type and every entity type, with their properties, for the form of a new item. */
    itemTypes: ItemType[];
    entityTypes: EntityType[];
    added: AddedStatistics;
    /** Those of the properties of the type, in its order. */
    charts: PropertyChart[];
};

export default function Statistics({ itemTypeId, itemTypes, entityTypes, added, charts }: Props) {
    const t = useTranslation();
    const { collectionMenu } = usePage<SharedProps>().props;
    const [adding, setAdding] = useState<ValuesDialogTarget | null>(null);
    const links = useEntityLinks(entityTypes, {});

    const shownType = itemTypes.find(({ id }) => id === itemTypeId);
    const count = shownType
        ? (collectionMenu.find(({ slug }) => slug === shownType.slug)?.count ?? 0)
        : totalOf(collectionMenu);

    return (
        <>
            <Head title={t('statistics.title')} />
            <div className="flex items-center justify-between gap-4">
                <h1 className="text-2xl font-semibold">{t('statistics.title')}</h1>
                <TypeSelect />
            </div>
            {itemTypes.length === 0 ? (
                <NoItemTypes />
            ) : count === 0 ? (
                <EmptyState
                    icon={ChartNoAxesColumnIcon}
                    title={t('statistics.empty_title')}
                    description={t('statistics.empty_description')}
                >
                    <AddItemButton itemTypes={itemTypes} shownType={shownType} onAdd={(type) => setAdding({ type })} />
                </EmptyState>
            ) : (
                <div className="grid gap-4 md:grid-cols-6">
                    <ChartCard
                        title={shownType?.plural ?? t('statistics.items')}
                        className={shownType ? 'md:col-span-2' : 'md:col-span-3'}
                    >
                        <p className="text-5xl font-semibold">{count}</p>
                    </ChartCard>
                    {!shownType && (
                        <ChartCard title={t('statistics.by_type')} className="md:col-span-3">
                            <HorizontalBars
                                bars={collectionMenu
                                    .filter(({ count }) => count > 0)
                                    .map(({ slug, plural, count }) => ({ key: slug, label: plural, count }))}
                            />
                        </ChartCard>
                    )}
                    <AddedCard added={added} className={shownType ? 'md:col-span-4' : 'md:col-span-6'} />
                    {charts.map((chart) => (
                        <PropertyCard key={chart.id} chart={chart} entityTypes={entityTypes} />
                    ))}
                </div>
            )}
            <ItemDialog links={links} target={adding} onChange={setAdding} />
        </>
    );
}

Statistics.layout = appLayout;

/** Below `lg`, where the tabs under the header don't show. */
function TypeSelect() {
    const t = useTranslation();
    const {
        props: { collectionMenu },
        url,
    } = usePage<SharedProps>();
    const links = statisticsLinks(collectionMenu, t('nav.all_items'), url);
    if (links.length === 0) return null;

    return (
        <ChoiceSelect
            label={t('statistics.shown')}
            value={links.find(({ href }) => isTab(url, href))?.href}
            choices={links.map(({ href, label }) => ({ value: href, label }))}
            onChange={(href) => router.visit(href)}
            className="w-40 min-w-0 lg:hidden"
        />
    );
}

function PropertyCard({ chart, entityTypes }: { chart: PropertyChart; entityTypes: EntityType[] }) {
    const t = useTranslation();
    const className = 'md:col-span-3';

    switch (chart.kind) {
        case 'entity':
            return (
                <EntityChart
                    chart={chart}
                    entityType={entityTypes.find(({ id }) => id === chart.entity_type_id)}
                    className={className}
                />
            );
        case 'number':
        case 'date':
            return (
                <ChartCard title={chart.label} className={className}>
                    <HorizontalBars
                        bars={chart.ranges.map((range) => ({
                            key: range.from,
                            label: rangeLabel(range),
                            count: range.count,
                        }))}
                    />
                </ChartCard>
            );
        case 'boolean':
            return (
                <ChartCard title={chart.label} className={className}>
                    <PartsBar
                        parts={[
                            { key: 'yes', label: t('common.yes'), count: chart.yes },
                            { key: 'no', label: t('common.no'), count: chart.no },
                            { key: 'not_set', label: t('items.not_set'), count: chart.not_set },
                        ]}
                    />
                </ChartCard>
            );
    }
}
