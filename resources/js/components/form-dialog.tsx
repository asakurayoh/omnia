import type { ReactNode } from 'react';

import { DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { cn } from '@/lib/utils';

/**
 * The frame of the dialogs that hold a form, like the item type and item dialogs, or a choice: a header and a footer
 * set apart by a border, around a body that scrolls on a short screen. `children` may be a form wrapping both the body
 * and the footer.
 */
export function FormDialogContent({
    title,
    description,
    children,
    wide,
    narrow,
}: {
    title: string;
    description?: ReactNode;
    children: ReactNode;
    wide?: boolean;
    /** A small dialog, like the choice of an item's type. */
    narrow?: boolean;
}) {
    return (
        <DialogContent
            className={cn(
                'flex max-h-[calc(100dvh-2rem)] flex-col gap-0 p-0',
                wide ? 'sm:max-w-2xl' : narrow ? 'sm:max-w-sm' : 'sm:max-w-lg',
            )}
        >
            <DialogHeader className="border-b p-6">
                <DialogTitle>{title}</DialogTitle>
                {description && <DialogDescription>{description}</DialogDescription>}
            </DialogHeader>
            {children}
        </DialogContent>
    );
}

export function FormDialogBody({ children }: { children: ReactNode }) {
    return <div className="flex min-h-0 flex-1 flex-col gap-6 overflow-y-auto p-6">{children}</div>;
}

/**
 * An edit dialog puts its primary action first, at the left, like the settings dialogs; on a phone its buttons stack at
 * full width. The wizard's buttons share the width side by side on a phone; from a tablet up, `sm:mr-auto` on the left
 * button pushes the primary action to the right.
 */
export function FormDialogFooter({ steps, children }: { steps?: boolean; children: ReactNode }) {
    return (
        <div
            className={
                steps
                    ? 'flex items-center gap-2 border-t px-6 py-4 *:flex-1 sm:*:flex-none'
                    : 'flex flex-col gap-2 border-t px-6 py-4 *:w-full sm:flex-row sm:items-center sm:*:w-auto'
            }
        >
            {children}
        </div>
    );
}
