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

/** Asks before deleting `target`; open while there is one. */
export function DeleteDialog<T>({
    target,
    title,
    description,
    onOpenChange,
    onConfirm,
}: {
    target: T | null;
    title: (target: T) => string;
    description: (target: T) => string;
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
                        <AlertDialogClose render={<Button type="button" variant="destructive" />} value="confirm">
                            {t('common.delete')}
                        </AlertDialogClose>
                    </AlertDialogFooter>
                </AlertDialogContent>
            )}
        </AlertDialog>
    );
}
