import * as ComboboxPrimitive from '@ui-sdk/react/combobox';
import { CheckIcon, ChevronDownIcon, XIcon } from 'lucide-react';
import * as React from 'react';

import { cn } from '@/lib/utils';

const Combobox = ComboboxPrimitive.Combobox;

/** The bordered box around the input and its buttons. Give its element to the list as its `anchor`. */
function ComboboxControl({ className, ...props }: React.ComponentProps<'div'>) {
    return (
        <div
            data-slot="combobox-control"
            className={cn(
                'border-input focus-within:border-ring focus-within:ring-ring/50 has-aria-invalid:ring-destructive/20 dark:has-aria-invalid:ring-destructive/40 has-aria-invalid:border-destructive dark:bg-input/30 flex min-h-9 w-full min-w-0 items-center gap-1.5 rounded-md border bg-transparent py-1 pr-2 pl-3 text-base shadow-xs transition-[color,box-shadow] focus-within:ring-[3px] md:text-sm',
                className,
            )}
            {...props}
        />
    );
}

function ComboboxInput({
    className,
    ...props
}: Omit<React.ComponentProps<typeof ComboboxPrimitive.ComboboxInput>, 'className'> & { className?: string }) {
    return (
        <ComboboxPrimitive.ComboboxInput
            className={cn(
                'placeholder:text-muted-foreground selection:bg-primary selection:text-primary-foreground min-w-16 flex-1 bg-transparent text-ellipsis outline-none disabled:cursor-not-allowed disabled:opacity-50',
                className,
            )}
            {...props}
        />
    );
}

/** A small button inside a field, at its right. */
const controlButton =
    'text-muted-foreground hover:text-foreground focus-visible:ring-ring/50 flex size-6 shrink-0 items-center justify-center rounded-sm outline-none focus-visible:ring-[3px] disabled:pointer-events-none disabled:opacity-50 [&_svg]:size-4';

function ComboboxTrigger({
    className,
    ...props
}: Omit<React.ComponentProps<typeof ComboboxPrimitive.ComboboxTrigger>, 'className' | 'children'> & {
    className?: string;
}) {
    return (
        <ComboboxPrimitive.ComboboxTrigger className={cn(controlButton, className)} {...props}>
            <ChevronDownIcon aria-hidden="true" />
        </ComboboxPrimitive.ComboboxTrigger>
    );
}

function ComboboxClear({
    className,
    ...props
}: Omit<React.ComponentProps<typeof ComboboxPrimitive.ComboboxClear>, 'className' | 'children'> & {
    className?: string;
}) {
    return (
        <ComboboxPrimitive.ComboboxClear className={cn(controlButton, className)} {...props}>
            <XIcon aria-hidden="true" />
        </ComboboxPrimitive.ComboboxClear>
    );
}

function ComboboxContent({
    className,
    side = 'bottom',
    sideOffset = 4,
    align = 'start',
    ...props
}: Omit<React.ComponentProps<typeof ComboboxPrimitive.ComboboxContent>, 'className'> & { className?: string }) {
    return (
        <ComboboxPrimitive.ComboboxContent
            side={side}
            sideOffset={sideOffset}
            align={align}
            className={cn(
                'bg-popover text-popover-foreground data-open:animate-in data-closed:animate-out data-closed:fade-out-0 data-open:fade-in-0 data-closed:zoom-out-95 data-open:zoom-in-95 z-50 max-h-[min(--spacing(72),var(--available-height))] w-(--anchor-width) origin-(--transform-origin) overflow-x-hidden overflow-y-auto rounded-md border p-1 shadow-md',
                className,
            )}
            {...props}
        />
    );
}

function ComboboxList(props: React.ComponentProps<typeof ComboboxPrimitive.ComboboxList>) {
    return <ComboboxPrimitive.ComboboxList {...props} />;
}

function ComboboxItem({
    className,
    children,
    ...props
}: Omit<React.ComponentProps<typeof ComboboxPrimitive.ComboboxItem>, 'className' | 'children'> & {
    className?: string;
    children: React.ReactNode;
}) {
    return (
        <ComboboxPrimitive.ComboboxItem
            className={cn(
                'data-highlighted:bg-accent data-highlighted:text-accent-foreground relative w-full cursor-default rounded-sm py-1.5 pr-8 pl-2 text-sm wrap-anywhere outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50',
                className,
            )}
            {...props}
        >
            {children}
            <ComboboxPrimitive.ComboboxItemIndicator className="pointer-events-none absolute top-2 right-2 flex size-4 items-center justify-center">
                <CheckIcon className="size-4" />
            </ComboboxPrimitive.ComboboxItemIndicator>
        </ComboboxPrimitive.ComboboxItem>
    );
}

/** Said in place of the list: nothing matches, it's loading, or it couldn't load. */
function ComboboxEmpty({
    className,
    ...props
}: Omit<React.ComponentProps<typeof ComboboxPrimitive.ComboboxEmpty>, 'className'> & { className?: string }) {
    return (
        <ComboboxPrimitive.ComboboxEmpty
            className={cn('text-muted-foreground px-2 py-1.5 text-sm empty:hidden', className)}
            {...props}
        />
    );
}

/** The values chosen as chips, each with its × button, before the input: for `multiple`. */
function ComboboxChipList({
    children,
    removeLabel,
}: {
    children: React.ReactNode;
    removeLabel: (label: string) => string;
}) {
    return (
        <ComboboxPrimitive.ComboboxChips className="flex min-w-0 flex-1 flex-wrap items-center gap-1.5">
            <ComboboxPrimitive.ComboboxValue>
                {({ value, labels }) =>
                    (value as string[]).map((chosen, index) => (
                        <ComboboxPrimitive.ComboboxChip
                            key={chosen}
                            value={chosen}
                            className="bg-secondary text-secondary-foreground focus-visible:ring-ring/50 flex max-w-full items-center gap-1 rounded-sm py-0.5 pr-0.5 pl-1.5 text-sm outline-none focus-visible:ring-[3px]"
                        >
                            <span className="truncate">{labels[index]}</span>
                            <ComboboxPrimitive.ComboboxChipRemove
                                aria-label={removeLabel(labels[index])}
                                className="text-muted-foreground hover:text-foreground flex size-5 shrink-0 items-center justify-center rounded-sm outline-none"
                            >
                                <XIcon aria-hidden="true" className="size-3.5" />
                            </ComboboxPrimitive.ComboboxChipRemove>
                        </ComboboxPrimitive.ComboboxChip>
                    ))
                }
            </ComboboxPrimitive.ComboboxValue>
            {children}
        </ComboboxPrimitive.ComboboxChips>
    );
}

export {
    Combobox,
    ComboboxChipList,
    ComboboxClear,
    ComboboxContent,
    ComboboxControl,
    ComboboxEmpty,
    ComboboxInput,
    ComboboxItem,
    ComboboxList,
    ComboboxTrigger,
    controlButton,
};
