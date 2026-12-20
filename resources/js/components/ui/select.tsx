import * as SelectPrimitive from '@ui-sdk/react/select';
import { CheckIcon, ChevronDownIcon } from 'lucide-react';
import * as React from 'react';

import { cn } from '@/lib/utils';

const Select = SelectPrimitive.Select;

function SelectGroup({
    className,
    ...props
}: Omit<React.ComponentProps<typeof SelectPrimitive.SelectGroup>, 'className'> & { className?: string }) {
    return <SelectPrimitive.SelectGroup className={cn('flex flex-col', className)} {...props} />;
}

function SelectValue({
    className,
    ...props
}: Omit<React.ComponentProps<typeof SelectPrimitive.SelectValue>, 'className'> & { className?: string }) {
    return (
        <SelectPrimitive.SelectValue className={cn('data-placeholder:text-muted-foreground', className)} {...props} />
    );
}

function SelectTrigger({
    className,
    size = 'default',
    children,
    ...props
}: Omit<React.ComponentProps<typeof SelectPrimitive.SelectTrigger>, 'className' | 'children'> & {
    className?: string;
    children?: React.ReactNode;
    size?: 'sm' | 'default';
}) {
    return (
        <SelectPrimitive.SelectTrigger
            data-size={size}
            className={cn(
                "border-input focus-visible:border-ring focus-visible:ring-ring/50 aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 aria-invalid:border-destructive dark:bg-input/30 dark:hover:bg-input/50 flex w-fit items-center justify-between gap-2 rounded-md border bg-transparent px-3 py-2 text-sm whitespace-nowrap shadow-xs transition-[color,box-shadow] outline-none focus-visible:ring-[3px] disabled:cursor-not-allowed disabled:opacity-50 data-[size=default]:h-9 data-[size=sm]:h-8 *:data-[slot=select-value]:line-clamp-1 *:data-[slot=select-value]:flex *:data-[slot=select-value]:items-center *:data-[slot=select-value]:gap-2 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4 [&_svg:not([class*='text-'])]:text-muted-foreground",
                className,
            )}
            {...props}
        >
            {children}
            <ChevronDownIcon className="size-4 opacity-50" />
        </SelectPrimitive.SelectTrigger>
    );
}

function SelectContent({
    className,
    side = 'bottom',
    sideOffset = 4,
    align = 'center',
    alignOffset = 0,
    alignItemWithTrigger = true,
    ...props
}: Omit<React.ComponentProps<typeof SelectPrimitive.SelectContent>, 'className'> & { className?: string }) {
    return (
        <SelectPrimitive.SelectContent
            side={side}
            sideOffset={sideOffset}
            align={align}
            alignOffset={alignOffset}
            alignItemWithTrigger={alignItemWithTrigger}
            data-align-trigger={alignItemWithTrigger}
            className={cn(
                'bg-popover text-popover-foreground data-open:animate-in data-closed:animate-out data-closed:fade-out-0 data-open:fade-in-0 data-closed:zoom-out-95 data-open:zoom-in-95 relative z-50 max-h-(--available-height) w-(--anchor-width) min-w-[8rem] origin-(--transform-origin) overflow-x-hidden overflow-y-auto rounded-md border p-1 shadow-md data-[align-trigger=true]:animate-none',
                className,
            )}
            {...props}
        />
    );
}

function SelectLabel({
    className,
    ...props
}: Omit<React.ComponentProps<typeof SelectPrimitive.SelectGroupLabel>, 'className'> & { className?: string }) {
    return (
        <SelectPrimitive.SelectGroupLabel
            className={cn('text-muted-foreground px-2 py-1.5 text-xs', className)}
            {...props}
        />
    );
}

function SelectItem({
    className,
    children,
    ...props
}: Omit<React.ComponentProps<typeof SelectPrimitive.SelectItem>, 'className' | 'children'> & {
    className?: string;
    children?: React.ReactNode;
}) {
    return (
        <SelectPrimitive.SelectItem
            className={cn(
                "data-highlighted:bg-accent data-highlighted:text-accent-foreground [&_svg:not([class*='text-'])]:text-muted-foreground relative flex w-full cursor-default items-center gap-2 rounded-sm py-1.5 pr-8 pl-2 text-sm outline-hidden select-none data-disabled:pointer-events-none data-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4",
                className,
            )}
            {...props}
        >
            <SelectPrimitive.SelectItemText className="flex items-center gap-2 whitespace-nowrap">
                {/* SelectItemText renders text only. Pass anything else as a function so it renders as written. */}
                {typeof children === 'string' ? children : () => children}
            </SelectPrimitive.SelectItemText>
            <SelectPrimitive.SelectItemIndicator className="absolute right-2 flex size-3.5 items-center justify-center">
                <CheckIcon className="size-4" />
            </SelectPrimitive.SelectItemIndicator>
        </SelectPrimitive.SelectItem>
    );
}

function SelectSeparator({
    className,
    ...props
}: Omit<React.ComponentProps<typeof SelectPrimitive.SelectSeparator>, 'className'> & { className?: string }) {
    return (
        <SelectPrimitive.SelectSeparator
            className={cn('bg-border pointer-events-none -mx-1 my-1 h-px', className)}
            {...props}
        />
    );
}

export { Select, SelectContent, SelectGroup, SelectItem, SelectLabel, SelectSeparator, SelectTrigger, SelectValue };
