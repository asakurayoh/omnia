import { XIcon } from 'lucide-react';
import { Dialog } from 'radix-ui';
import type { ReactNode } from 'react';

import { Button } from '@/components/ui/button';
import { Overlay } from '@/components/ui/overlay';
import { useTranslate } from '@/i18n';

export const Sheet = Dialog.Root;
export const SheetTrigger = Dialog.Trigger;

/** A dark panel from the right, in the colors of the menu. */
export function SheetContent({ title, children }: { title: string; children: ReactNode }) {
    const t = useTranslate();

    return (
        <Dialog.Portal>
            <Overlay />
            <Dialog.Content
                aria-describedby={undefined}
                className="fixed inset-y-0 right-0 z-50 flex w-80 max-w-[85vw] flex-col bg-sidebar text-sidebar-foreground [--ring:var(--sidebar-ring)]"
            >
                <div className="flex items-center justify-between gap-2 py-2 pr-2 pl-5">
                    <Dialog.Title className="min-w-0 font-semibold wrap-anywhere text-sidebar-strong">
                        {title}
                    </Dialog.Title>
                    <Dialog.Close asChild>
                        <Button variant="ghost" size="icon" aria-label={t('Close')} className="hover:bg-sidebar-accent">
                            <XIcon />
                        </Button>
                    </Dialog.Close>
                </div>
                {children}
            </Dialog.Content>
        </Dialog.Portal>
    );
}
