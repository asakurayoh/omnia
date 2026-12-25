import { Head, router, usePoll } from '@inertiajs/react';
import { ScrollTextIcon, SearchXIcon } from 'lucide-react';
import { useRef, useState } from 'react';

import { DevPageHeading } from '@/components/dev-page-heading';
import { EmptyState } from '@/components/empty-state';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { SegmentedControl, SegmentedControlItem } from '@/components/ui/segmented-control';
import { useFilterVisit } from '@/hooks/use-filter-visit';
import { useTranslation } from '@/lib/i18n';
import { cn } from '@/lib/utils';

/** The levels the page filters by, each with the more serious ones. */
type MinimumLevel = 'warning' | 'error';

type LogEntry = {
    /** In UTC. */
    time: string;
    level: 'trace' | 'debug' | 'info' | MinimumLevel;
    message: string;
    target: string;
    /** The request, command, job or task it comes from. */
    source: string | null;
    details: [name: string, value: string][];
};

type Props = {
    entries: LogEntry[];
    level: MinimumLevel | null;
    search: string;
    /** How many entries the page shows at most. */
    shown: number;
};

/** How often the list refreshes, in milliseconds. */
const refreshInterval = 2000;

const levelColors: Partial<Record<LogEntry['level'], string>> = {
    warning: 'bg-amber-100 text-amber-900 dark:bg-amber-950 dark:text-amber-300',
    error: 'bg-red-100 text-red-800 dark:bg-red-950 dark:text-red-300',
};

export default function Logs({ entries, level, search, shown }: Props) {
    const t = useTranslation();
    const visit = useFilterVisit();
    const { start, stop } = usePoll(refreshInterval, { only: ['entries'] });
    const [typed, setTyped] = useState(search);
    const searchInput = useRef<HTMLInputElement>(null);

    // Announced when the filters change, not at each refresh.
    const filters = `${level} ${search}`;
    const [announced, setAnnounced] = useState({ filters, count: entries.length });
    if (announced.filters !== filters) setAnnounced({ filters, count: entries.length });

    /** Refreshing waits meanwhile: it would cancel the pause while typing, or bring back the filters from before. */
    const filter = (level: MinimumLevel | null, search: string, typing = false) => {
        visit({ level: level ?? undefined, search: search || undefined }, { typing, onFinish: start });
        stop();
        router.cancelAll({ sync: false, prefetch: false });
    };

    return (
        <div className="mx-auto flex min-h-svh w-full max-w-6xl flex-col gap-4 p-4 pb-20">
            <Head title={t('logs.title')} />

            <header className="flex flex-col gap-1">
                <DevPageHeading title={t('logs.title')} />
                <p className="text-muted-foreground text-sm">{t('logs.description', { count: shown })}</p>
            </header>

            <div className="flex flex-wrap items-center gap-2">
                <SegmentedControl<MinimumLevel | 'all'>
                    value={level ?? 'all'}
                    onValueChange={(value) => filter(value === 'all' ? null : (value as MinimumLevel), typed)}
                    aria-label={t('logs.level')}
                >
                    <SegmentedControlItem value="all">{t('logs.all')}</SegmentedControlItem>
                    <SegmentedControlItem value="warning">{t('logs.warnings')}</SegmentedControlItem>
                    <SegmentedControlItem value="error">{t('logs.errors')}</SegmentedControlItem>
                </SegmentedControl>
                <Input
                    ref={searchInput}
                    type="search"
                    value={typed}
                    onChange={(event) => {
                        setTyped(event.target.value);
                        filter(level, event.target.value, true);
                    }}
                    placeholder={t('logs.search')}
                    aria-label={t('logs.search')}
                    className="sm:w-72"
                />
                <p role="status" className="sr-only">
                    {t('logs.results', { count: announced.count })}
                </p>
            </div>

            {entries.length > 0 ? (
                <ol className="divide-y rounded-md border font-mono text-xs">
                    {entries.map((entry) => (
                        <Entry key={`${entry.time} ${entry.target} ${entry.message}`} entry={entry} />
                    ))}
                </ol>
            ) : level || search ? (
                <EmptyState
                    icon={SearchXIcon}
                    title={t('logs.no_match')}
                    description={t('filters.no_match_description')}
                >
                    <Button
                        variant="outline"
                        onClick={() => {
                            // The button goes away with the filters.
                            searchInput.current?.focus();
                            setTyped('');
                            filter(null, '');
                        }}
                    >
                        {t('filters.clear')}
                    </Button>
                </EmptyState>
            ) : (
                <EmptyState icon={ScrollTextIcon} title={t('logs.empty')} description={t('logs.empty_description')} />
            )}
        </div>
    );
}

function Entry({ entry }: { entry: LogEntry }) {
    // The line of a finished request already starts with its method and path.
    const source = entry.source && !entry.message.startsWith(entry.source) ? entry.source : null;

    return (
        <li className="flex flex-col gap-1 px-3 py-2 md:flex-row md:gap-3">
            <div className="flex shrink-0 items-start gap-3">
                <time dateTime={entry.time} className="text-muted-foreground py-0.5 tabular-nums">
                    {localTime(entry.time)}
                </time>
                <Badge
                    variant="secondary"
                    className={cn('w-16 font-mono', levelColors[entry.level] ?? 'text-muted-foreground')}
                >
                    {entry.level}
                </Badge>
            </div>
            <div className="flex min-w-0 flex-1 flex-col gap-0.5 py-0.5">
                {source && <span className="font-semibold wrap-anywhere">{source}</span>}
                <span className="wrap-anywhere whitespace-pre-wrap">{entry.message}</span>
                <span className="text-muted-foreground wrap-anywhere">
                    {[entry.target, ...entry.details.map(([name, value]) => `${name}=${value}`)].join(' ')}
                </span>
            </div>
        </li>
    );
}

/** The date and time where the browser is, like `2026-12-25 08:00:09`, which Swedish writes the way logs do. */
function localTime(time: string): string {
    return new Date(time).toLocaleString('sv-SE');
}
