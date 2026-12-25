import { ListFilterIcon, SearchXIcon } from 'lucide-react';
import { type ReactNode, useId, useRef, useState } from 'react';

import { EmptyState } from '@/components/empty-state';
import { FilterChip } from '@/components/filters/filter-chip';
import { SortFields, SortSelect } from '@/components/filters/sort-fields';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Separator } from '@/components/ui/separator';
import { Sheet, SheetContent, SheetFooter, SheetHeader, SheetTitle, SheetTrigger } from '@/components/ui/sheet';
import { useTranslation } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { ListSort, SortOrder } from '@/types';

/** A filter that applies: what its chip says, like “Year: 2018”, and what its cross does. */
export type ActiveFilter = { key: string; label: string; onRemove: () => void };

type Props = {
    /** The title of the page, and what goes with it. */
    heading: ReactNode;
    /**
     * The fields of the filters, which show in the column or in the panel: they take their ids from `useId`.
     * Without them, the list has no filters.
     */
    fields?: ReactNode;
    /** The order of the list and what changes it, unless it always has the same. */
    sorting?: { sort: ListSort; onChange: (order: SortOrder) => void };
    /** What goes at the top of the column, above the order. */
    aside?: ReactNode;
    /** What goes at the end of the row of the filters and the order, below `lg`. */
    rowEnd?: ReactNode;
    active: ActiveFilter[];
    /** Whether there is something to clear without any active filter. */
    clearable?: boolean;
    onClear: () => void;
    /** How many match, like “3 books”; only a list with filters says it. */
    results?: string;
    /** What the page says in place of the list when nothing matches. */
    noMatch: string | null;
    /** The list, with its links to the other pages. */
    children: ReactNode;
};

/**
 * A list with its order and its filters: from `lg` up, in a column at its right; below, the order in a small select, and
 * the filters in a panel that a button opens, with a chip for each active one. What they are is up to the page.
 */
export function FilteredList({
    heading,
    fields,
    sorting,
    aside,
    rowEnd,
    active,
    clearable = false,
    onClear,
    results = '',
    noMatch,
    children,
}: Props) {
    const t = useTranslation();
    const titleId = useId();
    const canClear = clearable || active.length > 0;
    const [open, setOpen] = useState(false);
    const title = useRef<HTMLHeadingElement>(null);
    const trigger = useRef<HTMLButtonElement>(null);
    const showButton = useRef<HTMLButtonElement>(null);

    /** What removes a filter goes away with it: the focus stays near the filters, wherever they show. */
    const keepFocus = () => {
        const near = [showButton, trigger, title].find(({ current }) => current?.getClientRects().length);
        near?.current?.focus();
    };
    const clear = () => {
        keepFocus();
        onClear();
    };
    const announcement = (
        <p role="status" className="sr-only">
            {noMatch ?? results}
        </p>
    );

    return (
        <div className="lg:grid lg:grid-cols-[minmax(0,1fr)_15rem] lg:gap-8">
            <div className="flex w-full max-w-prose min-w-0 flex-col gap-6 lg:max-w-none">
                {heading}
                <div className="flex flex-wrap items-center gap-2 lg:hidden">
                    {/* A single row, however narrow: the order is what shrinks. */}
                    <div className={cn('flex max-w-full min-w-0 items-center gap-2', rowEnd && 'w-full')}>
                        {fields && (
                            <Sheet side="right" open={open} onOpenChange={setOpen}>
                                <SheetTrigger
                                    ref={trigger}
                                    render={<Button variant="outline" size="sm" className="shrink-0" />}
                                >
                                    <ListFilterIcon />
                                    {t('filters.title')}
                                    {active.length > 0 && (
                                        <Badge className="h-5 min-w-5 rounded-full px-1.5 tabular-nums">
                                            {active.length}
                                        </Badge>
                                    )}
                                </SheetTrigger>
                                <SheetContent closeLabel={t('common.close')} className="w-[88%] gap-0">
                                    <SheetHeader className="h-14 justify-center border-b px-5">
                                        <SheetTitle>{t('filters.title')}</SheetTitle>
                                    </SheetHeader>
                                    <div className="min-h-0 flex-1 overflow-y-auto p-5">{fields}</div>
                                    <SheetFooter className="mt-0 flex-row flex-wrap border-t px-5 py-3">
                                        <Button
                                            ref={showButton}
                                            onClick={() => setOpen(false)}
                                            className="h-auto min-h-9 max-w-full whitespace-normal"
                                        >
                                            {t('filters.show', { results })}
                                        </Button>
                                        {canClear && (
                                            <Button variant="ghost" onClick={clear}>
                                                {t('filters.clear')}
                                            </Button>
                                        )}
                                    </SheetFooter>
                                    {announcement}
                                </SheetContent>
                            </Sheet>
                        )}
                        {sorting && <SortSelect {...sorting} />}
                        {rowEnd && <div className="ml-auto shrink-0">{rowEnd}</div>}
                    </div>
                    {active.map(({ key, label, onRemove }) => (
                        <FilterChip
                            key={key}
                            label={label}
                            onClick={() => {
                                keepFocus();
                                onRemove();
                            }}
                        />
                    ))}
                </div>
                {noMatch ? (
                    <EmptyState icon={SearchXIcon} title={noMatch} description={t('filters.no_match_description')}>
                        <Button variant="outline" onClick={clear}>
                            {t('filters.clear')}
                        </Button>
                    </EmptyState>
                ) : (
                    children
                )}
                {announcement}
            </div>
            <div className="hidden flex-col gap-5 lg:flex">
                {aside}
                {sorting && <SortFields {...sorting} />}
                {sorting && fields && <Separator />}
                {fields && (
                    <section aria-labelledby={titleId} className="flex flex-col gap-4">
                        <div className="flex h-9 items-center justify-between gap-2">
                            <h2 id={titleId} ref={title} tabIndex={-1} className="text-sm font-semibold outline-none">
                                {t('filters.title')}
                            </h2>
                            {canClear && (
                                <Button
                                    variant="ghost"
                                    size="sm"
                                    onClick={clear}
                                    className="text-muted-foreground -mr-3 font-normal"
                                >
                                    {t('filters.clear')}
                                </Button>
                            )}
                        </div>
                        {fields}
                    </section>
                )}
            </div>
        </div>
    );
}
