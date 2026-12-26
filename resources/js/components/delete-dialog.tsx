import type { ReactNode } from 'react';

import {
    AlertDialog,
    AlertDialogClose,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import { useRetained } from '@/hooks/use-retained';
import { useTranslation } from '@/lib/i18n';
import { bodyContainer } from '@/lib/utils';

/**
 * Asks before deleting `target`, or before another change that needs it, which `confirmVariant` then keeps from looking
 * like a deletion; open while there is one. `overForm` is for a dialog that a form opens: it is rendered
 * at the end of the body, out of that form.
 */
export function DeleteDialog<T>({
    target,
    title,
    description,
    confirmLabel,
    confirmVariant = 'destructive',
    overForm = false,
    onOpenChange,
    onConfirm,
}: {
    target: T | null;
    title: (target: T) => string;
    description: (target: T) => ReactNode;
    confirmLabel?: string | ((target: T) => string);
    confirmVariant?: 'destructive' | 'default';
    overForm?: boolean;
    onOpenChange: (open: boolean) => void;
    onConfirm: (target: T) => void;
}) {
    const t = useTranslation();
    const shown = useRetained(target);

    return (
        <AlertDialog
            open={!!target}
            onOpenChange={(open, details) => {
                if (!open && target && details.returnValue === 'confirm') onConfirm(target);
                onOpenChange(open);
            }}
            container={overForm ? bodyContainer() : undefined}
        >
            {shown && (
                <AlertDialogContent>
                    <AlertDialogHeader>
                        <AlertDialogTitle>{title(shown)}</AlertDialogTitle>
                        <AlertDialogDescription>{description(shown)}</AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogClose render={<Button type="button" variant="outline" />}>
                            {t('common.cancel')}
                        </AlertDialogClose>
                        <AlertDialogClose render={<Button type="button" variant={confirmVariant} />} value="confirm">
                            {(typeof confirmLabel === 'function' ? confirmLabel(shown) : confirmLabel) ??
                                t('common.delete')}
                        </AlertDialogClose>
                    </AlertDialogFooter>
                </AlertDialogContent>
            )}
        </AlertDialog>
    );
}
