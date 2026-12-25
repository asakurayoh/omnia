import { router, usePage } from '@inertiajs/react';
import { useEffect } from 'react';

import { ChoiceSelect } from '@/components/choice-select';
import { ChartCard, Columns } from '@/components/statistics/charts';
import { isOne, useTranslation } from '@/lib/i18n';
import { pathOf } from '@/lib/navigation';
import { monthLabels, rangeLabel, totalOf } from '@/lib/statistics';
import { browserTimeZone } from '@/lib/time-zone';
import type { AddedStatistics } from '@/types';

const lastMonths = 'last_months';

/** The items added over a period, which a select changes without changing the rest of the page. */
export function AddedCard({ added, className }: { added: AddedStatistics; className?: string }) {
    const t = useTranslation();
    const path = pathOf(usePage().url);
    const total = totalOf(added.columns);
    const choices = [
        { value: lastMonths, label: t('statistics.last_months') },
        ...added.years.map((year) => ({ value: String(year), label: String(year) })),
        { value: 'all', label: t('statistics.all_years') },
    ];

    const show = (period: string | null) =>
        router.get(
            path,
            { ...(period && { period }), tz: added.tz ?? browserTimeZone() },
            { only: ['added'], preserveState: true, preserveScroll: true, replace: true },
        );

    // A link to the page doesn't know the browser's time zone: its months are then those of UTC.
    useEffect(() => {
        if (!added.tz) show(added.period);
    }, []);

    return (
        <ChartCard
            title={t('statistics.added')}
            note={t(isOne(total, t) ? 'statistics.added_one' : 'statistics.added_other', { count: total })}
            className={className}
            action={
                <ChoiceSelect
                    label={t('statistics.period')}
                    value={added.period ?? lastMonths}
                    choices={choices}
                    onChange={(period) => show(period === lastMonths ? null : period)}
                    className="w-44 shrink-0"
                />
            }
        >
            <Columns
                columns={added.columns.map((column) => {
                    if (added.period === 'all') {
                        return { key: column.from, label: rangeLabel(column), count: column.count };
                    }
                    const { short, narrow, full } = monthLabels(column.from, t.locale);

                    return { key: column.from, label: short, narrow, full, count: column.count };
                })}
            />
        </ChartCard>
    );
}
