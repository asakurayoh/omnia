import type { ReactNode } from 'react';

import { Card } from '@/components/ui/card';
import { useTranslation } from '@/lib/i18n';
import { percentage, totalOf } from '@/lib/statistics';
import { cn } from '@/lib/utils';

/**
 * The charts are only to look at: plain bars that screen readers skip, beside the labels and the numbers they read (see
 * `docs/design.md`).
 */

export function ChartCard({
    title,
    titleId,
    note,
    action,
    className,
    children,
}: {
    title: string;
    titleId?: string;
    /** A muted line under the title. */
    note?: string;
    /** At the right of the title. */
    action?: ReactNode;
    className?: string;
    children: ReactNode;
}) {
    return (
        <Card className={cn('min-w-0 gap-5 px-4 sm:px-6', className)}>
            <div className="flex items-start justify-between gap-3">
                <div className="flex min-w-0 flex-col gap-1.5">
                    <h2 id={titleId} className="leading-tight font-semibold wrap-anywhere">
                        {title}
                    </h2>
                    {note && (
                        <p aria-live="polite" className="text-muted-foreground text-sm">
                            {note}
                        </p>
                    )}
                </div>
                {action}
            </div>
            {children}
        </Card>
    );
}

export type Bar = { key: string; label: string; count: number };

/** A horizontal bar for each label, which wraps when it's long. */
export function HorizontalBars({ bars }: { bars: Bar[] }) {
    const most = Math.max(...bars.map(({ count }) => count));

    return (
        <dl className="grid grid-cols-[fit-content(50%)_minmax(0,1fr)] gap-x-3 gap-y-2.5 text-sm">
            {bars.map(({ key, label, count }) => (
                <div key={key} className="col-span-2 grid grid-cols-subgrid items-center">
                    <dt className="wrap-anywhere">{label}</dt>
                    <dd className="flex items-center gap-2">
                        {count > 0 && (
                            <span
                                aria-hidden
                                className="bg-foreground/80 h-3.5 min-w-0.5 rounded-r-sm"
                                // The longest bar leaves room for its number.
                                style={{ width: `calc((100% - 3.5rem) * ${count / most})` }}
                            />
                        )}
                        <span className="text-muted-foreground">{count}</span>
                    </dd>
                </div>
            ))}
        </dl>
    );
}

export type Column = Bar & {
    /** What a narrow column shows instead of the label. */
    narrow?: string;
    /** What screen readers read instead of the label. */
    full?: string;
};

/** A vertical bar for each label, up to 12. In a narrow card, a label that has no shorter form and is long stands up. */
export function Columns({ columns }: { columns: Column[] }) {
    const most = Math.max(1, ...columns.map(({ count }) => count));

    return (
        <div className="@container">
            <dl className="flex gap-1 text-[0.625rem] @md:gap-3 @md:text-xs">
                {columns.map(({ key, label, narrow, full, count }) => (
                    <div key={key} className="text-muted-foreground flex min-w-0 flex-1 basis-0 flex-col items-center">
                        <dt className="order-last flex justify-center pt-2 whitespace-nowrap">
                            {full && <span className="sr-only">{full}</span>}
                            <span
                                aria-hidden={full ? true : undefined}
                                className={cn(
                                    narrow && 'hidden @md:inline',
                                    label.length > 4 &&
                                        !narrow &&
                                        '[writing-mode:vertical-rl] @md:[writing-mode:initial]',
                                )}
                            >
                                {label}
                            </span>
                            {narrow && (
                                <span aria-hidden className="@md:hidden">
                                    {narrow}
                                </span>
                            )}
                        </dt>
                        <dd className="flex h-44 w-full flex-col items-center justify-end border-b">
                            <span className="pb-1.5">{count}</span>
                            {count > 0 && (
                                <span
                                    aria-hidden
                                    className="bg-foreground/80 min-h-0.5 w-full max-w-10 rounded-t-sm"
                                    style={{ height: `calc((100% - 1.5rem) * ${count / most})` }}
                                />
                            )}
                        </dd>
                    </div>
                ))}
            </dl>
        </div>
    );
}

/** One bar in parts, each with its number and percentage under it. */
export function PartsBar({ parts }: { parts: Bar[] }) {
    const t = useTranslation();
    const whole = totalOf(parts);
    const shades = ['bg-foreground/80', 'bg-foreground/40', 'bg-foreground/15'];

    return (
        <div className="flex flex-col gap-4 text-sm">
            <div aria-hidden className="flex h-5 gap-0.5 overflow-hidden rounded-md">
                {parts.map(({ key, count }, index) =>
                    count > 0 ? (
                        <span key={key} className={cn('min-w-0.5', shades[index])} style={{ flex: `${count} 1 0%` }} />
                    ) : null,
                )}
            </div>
            <dl className="flex flex-wrap gap-x-5 gap-y-2">
                {parts.map(({ key, label, count }, index) => (
                    <div key={key} className="flex items-center gap-2">
                        <dt className="flex items-center gap-2">
                            <span aria-hidden className={cn('size-2.5 rounded-xs', shades[index])} />
                            {label}
                        </dt>
                        <dd className="text-muted-foreground">
                            {count} ({percentage(count, whole, t.locale)})
                        </dd>
                    </div>
                ))}
            </dl>
        </div>
    );
}
