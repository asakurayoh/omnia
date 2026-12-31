import { Dialog as Root } from 'radix-ui';
import type { ReactNode } from 'react';

import { Overlay } from '@/components/ui/overlay';

export const Dialog = Root.Root;
export const DialogTrigger = Root.Trigger;
export const DialogClose = Root.Close;

interface Props {
    title: string;
    description?: string;
    /** The content, then the buttons in a `DialogFooter`. */
    children: ReactNode;
}

export function DialogContent({ title, description, children }: Props) {
    return (
        <Root.Portal>
            <Overlay />
            <Root.Content
                {...(!description && { 'aria-describedby': undefined })}
                className="fixed top-1/2 left-1/2 z-50 flex max-h-[calc(100svh-2rem)] w-[calc(100vw-2rem)] max-w-lg -translate-1/2 flex-col gap-4 overflow-y-auto rounded-lg border bg-card p-[min(--spacing(6),8vw)] wrap-anywhere shadow-lg"
            >
                <div className="flex flex-col gap-1.5">
                    <Root.Title className="text-lg font-semibold">{title}</Root.Title>
                    {description && (
                        <Root.Description className="text-sm text-muted-foreground">{description}</Root.Description>
                    )}
                </div>
                {children}
            </Root.Content>
        </Root.Portal>
    );
}

export function DialogFooter({ children }: { children: ReactNode }) {
    return <div className="flex flex-wrap justify-end gap-2 *:max-w-full">{children}</div>;
}
