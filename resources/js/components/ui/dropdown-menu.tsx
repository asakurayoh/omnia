import { DropdownMenu as Menu } from 'radix-ui';
import type { ComponentProps } from 'react';

import { cn } from '@/lib/utils';

export const DropdownMenu = Menu.Root;
export const DropdownMenuTrigger = Menu.Trigger;

export function DropdownMenuContent({ className, sideOffset = 4, ...props }: ComponentProps<typeof Menu.Content>) {
    return (
        <Menu.Portal>
            <Menu.Content
                sideOffset={sideOffset}
                className={cn(
                    'z-50 max-h-(--radix-dropdown-menu-content-available-height) min-w-40 overflow-y-auto rounded-md border bg-card p-1 text-foreground shadow-md',
                    className,
                )}
                {...props}
            />
        </Menu.Portal>
    );
}

export function DropdownMenuItem({ className, ...props }: ComponentProps<typeof Menu.Item>) {
    return (
        <Menu.Item
            className={cn(
                'flex min-h-11 cursor-pointer items-center gap-2.5 rounded-sm px-2.5 py-1.5 text-sm wrap-anywhere -outline-offset-2 data-disabled:pointer-events-none data-disabled:opacity-50 data-highlighted:bg-foreground/5 lg:min-h-8 [&_svg]:size-4 [&_svg]:shrink-0',
                className,
            )}
            {...props}
        />
    );
}
