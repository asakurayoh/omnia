import type { ReactNode } from 'react';

import { useTranslation } from '@/lib/i18n';

/** The two dates of a period, one under the other, each after what it is: a date needs the width of the column. */
export function PeriodRows({ from, to }: { from: ReactNode; to: ReactNode }) {
    const t = useTranslation();

    return (
        <div className="grid grid-cols-[auto_minmax(0,1fr)] items-center gap-2">
            <span aria-hidden="true" className="text-muted-foreground text-sm">
                {t('filters.from')}
            </span>
            {from}
            <span aria-hidden="true" className="text-muted-foreground text-sm">
                {t('filters.to')}
            </span>
            {to}
        </div>
    );
}
