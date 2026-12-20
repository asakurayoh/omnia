import type { ReactNode } from 'react';

import { DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';

/**
 * The frame of the item type dialogs: a header and a footer set apart by a border, around a body that scrolls on a
 * short screen. `children` may be a form wrapping both the body and the footer.
 */
export function ItemTypeDialogContent({
    title,
    description,
    children,
    wide,
}: {
    title: string;
    description?: ReactNode;
    children: ReactNode;
    wide?: boolean;
}) {
    return (
        <DialogContent
            className={
                wide
                    ? 'flex max-h-[calc(100dvh-2rem)] flex-col gap-0 p-0 sm:max-w-2xl'
                    : 'flex max-h-[calc(100dvh-2rem)] flex-col gap-0 p-0 sm:max-w-lg'
            }
        >
            <DialogHeader className="border-b p-6">
                <DialogTitle>{title}</DialogTitle>
                {description && <DialogDescription>{description}</DialogDescription>}
            </DialogHeader>
            {children}
        </DialogContent>
    );
}

export function ItemTypeDialogBody({ children }: { children: ReactNode }) {
    return <div className="flex min-h-0 flex-1 flex-col gap-6 overflow-y-auto p-6">{children}</div>;
}

/**
 * An edit dialog puts its primary action first, at the left, like the settings dialogs; on a phone its buttons stack at
 * full width. The wizard's buttons share the width side by side on a phone; from a tablet up, `sm:mr-auto` on the left
 * button pushes the primary action to the right.
 */
export function ItemTypeDialogFooter({ steps, children }: { steps?: boolean; children: ReactNode }) {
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
