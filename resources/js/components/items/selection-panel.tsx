import { ChevronUpIcon, PencilIcon, Trash2Icon, XIcon } from 'lucide-react';
import { useEffect, useId, useRef, useState } from 'react';

import { Button } from '@/components/ui/button';
import { Sheet, SheetContent, SheetHeader, SheetTitle, SheetTrigger } from '@/components/ui/sheet';
import type { ItemSelection } from '@/hooks/use-item-selection';
import { useTranslation } from '@/lib/i18n';
import { cn } from '@/lib/utils';

type Props = {
    selection: ItemSelection;
    /** How many are selected, like “3 books selected”. */
    title: string;
    nameOf: (id: string) => string | undefined;
    /** Why no property can be edited, although items are selected. */
    noProperty?: string;
    onEdit: () => void;
    onDelete: () => void;
};

/** From `lg` up, at the top of the list's column: the selected items by name, and what can be done with them. */
export function SelectionBox({ selection, title, nameOf, ...actions }: Props) {
    const titleId = useId();
    const heading = useRef<HTMLHeadingElement>(null);

    // The button that started the selection is gone.
    useEffect(() => {
        if (document.activeElement === document.body) heading.current?.focus({ preventScroll: true });
    }, []);

    return (
        <section aria-labelledby={titleId} className="flex flex-col gap-3 rounded-xl border p-4 shadow-sm">
            <div className="flex items-start justify-between gap-2">
                <h2
                    id={titleId}
                    ref={heading}
                    tabIndex={-1}
                    className="min-w-0 pt-0.5 text-sm font-semibold break-words outline-none"
                >
                    {title}
                </h2>
                <Announcement>{title}</Announcement>
                <DoneButton selection={selection} className="-mt-1 -mr-2" />
            </div>
            <SelectedItems selection={selection} nameOf={nameOf} className="max-h-60 text-sm" />
            <SelectAll selection={selection} />
            <Actions selection={selection} {...actions} className="flex-col" />
        </section>
    );
}

/** Below `lg`, at the bottom of the screen: the count, which opens the list of the selected items, and the actions. */
export function SelectionBar({ selection, title, nameOf, ...actions }: Props) {
    const t = useTranslation();
    const [open, setOpen] = useState(false);

    return (
        <>
            {/* The room that the bar takes over the end of the page. */}
            <div className="h-28 lg:hidden" />
            <div
                data-slot="selection-bar"
                className="bg-background fixed inset-x-0 bottom-0 z-40 border-t px-6 pt-2 pb-[max(0.75rem,env(safe-area-inset-bottom))] lg:hidden"
            >
                <div className="mx-auto flex max-w-prose flex-col gap-2">
                    <div className="flex items-center justify-between gap-2">
                        <Sheet side="bottom" open={open} onOpenChange={setOpen}>
                            <SheetTrigger
                                render={
                                    <Button
                                        variant="ghost"
                                        size="sm"
                                        className="-ml-2.5 h-auto min-h-8 min-w-0 text-left font-semibold whitespace-normal"
                                    />
                                }
                            >
                                {title}
                                <ChevronUpIcon />
                            </SheetTrigger>
                            <SheetContent
                                closeLabel={t('common.close')}
                                className="max-h-[80dvh] gap-0 rounded-t-xl pb-[env(safe-area-inset-bottom)]"
                            >
                                <SheetHeader className="min-h-14 justify-center border-b px-6 pr-12">
                                    <SheetTitle className="text-base">{title}</SheetTitle>
                                </SheetHeader>
                                <div className="flex min-h-0 flex-col gap-3 px-6 py-4">
                                    <SelectedItems selection={selection} nameOf={nameOf} />
                                    <SelectAll selection={selection} />
                                </div>
                            </SheetContent>
                        </Sheet>
                        <Announcement>{title}</Announcement>
                        <DoneButton selection={selection} className="-mr-3" />
                    </div>
                    <Actions selection={selection} {...actions} className="flex-wrap" />
                </div>
            </div>
        </>
    );
}

/** Says the count as it changes: it's apart from the title, whose name a screen reader would lose. */
function Announcement({ children }: { children: string }) {
    return (
        <p role="status" className="sr-only">
            {children}
        </p>
    );
}

function DoneButton({ selection, className }: { selection: ItemSelection; className: string }) {
    const t = useTranslation();

    return (
        <Button
            variant="ghost"
            size="sm"
            className={cn('text-muted-foreground font-normal', className)}
            onClick={selection.stop}
        >
            {t('selection.done')}
        </Button>
    );
}

function SelectAll({ selection }: { selection: ItemSelection }) {
    const t = useTranslation();

    return (
        <Button
            variant="link"
            size="sm"
            className="text-muted-foreground hover:text-foreground h-auto self-start px-0 font-normal underline"
            disabled={selection.total === 0}
            onClick={selection.toggleAll}
        >
            {t('selection.all', { count: selection.total })}
        </Button>
    );
}

/** The names of the selected items, each with a cross that removes it. The list scrolls when it's long. */
function SelectedItems({ selection, nameOf, className }: Pick<Props, 'selection' | 'nameOf'> & { className?: string }) {
    const t = useTranslation();
    const list = useRef<HTMLUListElement>(null);
    if (selection.ids.length === 0) {
        return <p className={cn('text-muted-foreground', className)}>{t('selection.none')}</p>;
    }

    return (
        <ul
            ref={list}
            tabIndex={-1}
            className={cn('-mr-2 flex min-h-0 flex-col gap-0.5 overflow-y-auto outline-none', className)}
        >
            {selection.ids.map((id) => {
                const name = nameOf(id);

                return (
                    <li key={id} className="flex shrink-0 items-start justify-between gap-2">
                        <span className="min-w-0 py-0.5 break-words">{name ?? '…'}</span>
                        <Button
                            variant="ghost"
                            size="icon"
                            className="text-muted-foreground size-6"
                            aria-label={t('selection.remove', { name: name ?? '…' })}
                            onClick={() => {
                                // The cross goes away with its row.
                                list.current?.focus({ preventScroll: true });
                                selection.toggle(id);
                            }}
                        >
                            <XIcon />
                        </Button>
                    </li>
                );
            })}
        </ul>
    );
}

function Actions({
    selection,
    noProperty,
    onEdit,
    onDelete,
    className,
}: Pick<Props, 'selection' | 'noProperty' | 'onEdit' | 'onDelete'> & { className: string }) {
    const t = useTranslation();
    const reasonId = useId();
    const none = selection.ids.length === 0 || !selection.ready;
    const reason = !none && noProperty;

    return (
        <div className={cn('flex gap-2', className)}>
            <Button
                variant="outline"
                size="sm"
                className="grow has-[>svg]:px-2"
                disabled={none || !!noProperty}
                aria-describedby={reason ? reasonId : undefined}
                onClick={onEdit}
            >
                <PencilIcon />
                {t('selection.edit')}
            </Button>
            {reason && (
                <p
                    id={reasonId}
                    className="text-muted-foreground order-last basis-full text-xs in-[section]:order-none in-[section]:basis-auto"
                >
                    {reason}
                </p>
            )}
            <Button
                variant="outline"
                size="sm"
                className="text-destructive hover:text-destructive has-[>svg]:px-2"
                disabled={none}
                onClick={onDelete}
            >
                <Trash2Icon />
                {t('common.delete')}
            </Button>
        </div>
    );
}
