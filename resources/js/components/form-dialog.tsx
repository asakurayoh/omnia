import type { ComponentProps, ReactNode } from 'react';

import { DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { cn } from '@/lib/utils';

/**
 * The frame of every dialog but the confirmations: a header and a footer set apart by a border, around a body that
 * scrolls alone on a short screen, so the title and the buttons stay in view. `children` may be a form wrapping both
 * the body and the footer. The frame's margins narrow on a phone, where every pixel of width counts.
 */
export function FormDialogContent({
    title,
    badge,
    description,
    children,
    wide,
    extraWide,
    narrow,
    finalFocus,
    className,
}: {
    title: string;
    /** Beside the title, like the template the header preview uses. */
    badge?: ReactNode;
    description?: ReactNode;
    children: ReactNode;
    wide?: boolean;
    /** The header dialogs, whose templates need the width. */
    extraWide?: boolean;
    /** A small dialog, like the choice of an item's type. */
    narrow?: boolean;
    /** Where the focus goes once it closes, when it isn't what opened it. */
    finalFocus?: ComponentProps<typeof DialogContent>['finalFocus'];
    /** Another width from a tablet up, like `sm:max-w-xl`. */
    className?: string;
}) {
    return (
        <DialogContent
            finalFocus={finalFocus}
            className={cn(
                'flex max-h-[calc(100dvh-2rem)] flex-col gap-0 p-0',
                extraWide ? 'sm:max-w-4xl' : wide ? 'sm:max-w-2xl' : narrow ? 'sm:max-w-sm' : 'sm:max-w-lg',
                className,
            )}
        >
            <DialogHeader className="border-b pt-3 pr-10 pb-3 pl-3 sm:pt-5 sm:pl-5">
                <div className="flex flex-wrap items-center gap-2">
                    <DialogTitle>{title}</DialogTitle>
                    {badge}
                </div>
                {description && <DialogDescription>{description}</DialogDescription>}
            </DialogHeader>
            {children}
        </DialogContent>
    );
}

export function FormDialogBody({ children }: { children: ReactNode }) {
    // What is scrolled into view keeps the same margin as at the ends.
    return (
        <div className="flex min-h-0 flex-1 scroll-py-4 flex-col gap-4 overflow-y-auto px-3 py-4 sm:px-5">
            {children}
        </div>
    );
}

/**
 * An edit dialog puts its primary action first, at the left, like the settings dialogs; on a phone its buttons stack at
 * full width. The wizard's buttons share the width side by side on a phone; from a tablet up, `sm:mr-auto` on the left
 * button pushes the primary action to the right.
 */
export function FormDialogFooter({ steps, children }: { steps?: boolean; children: ReactNode }) {
    return (
        <div
            data-slot="form-dialog-footer"
            className={cn(
                'border-t px-3 py-2.5 sm:px-5',
                steps
                    ? 'flex items-center gap-2 *:flex-1 sm:*:flex-none'
                    : 'flex flex-col gap-2 *:w-full sm:flex-row sm:items-center sm:*:w-auto',
            )}
        >
            {children}
        </div>
    );
}
