import type { ReactNode } from 'react';

import { Button } from '@/components/ui/button';
import { DialogClose, DialogFooter } from '@/components/ui/dialog';
import { useTranslate } from '@/i18n';

/** The buttons of a dialog, after the one that closes it. */
export function DialogButtons({ children }: { children: ReactNode }) {
    const t = useTranslate();

    return (
        <DialogFooter>
            <DialogClose asChild>
                <Button variant="outline">{t('Cancel')}</Button>
            </DialogClose>
            {children}
        </DialogFooter>
    );
}
