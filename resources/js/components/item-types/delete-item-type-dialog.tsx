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
import type { ItemType } from '@/types';

/** Asks before deleting an item type, since its properties go with it. */
export function DeleteItemTypeDialog({
    itemType,
    onOpenChange,
    onConfirm,
}: {
    itemType: ItemType | null;
    onOpenChange: (open: boolean) => void;
    onConfirm: (itemType: ItemType) => void;
}) {
    const t = useTranslation();
    const shown = useRetained(itemType);

    return (
        <AlertDialog
            open={!!itemType}
            onOpenChange={(open, details) => {
                if (!open && itemType && details.returnValue === 'confirm') onConfirm(itemType);
                onOpenChange(open);
            }}
        >
            {shown && (
                <AlertDialogContent>
                    <AlertDialogHeader>
                        <AlertDialogTitle>{t('item_types.delete_title', { name: shown.plural })}</AlertDialogTitle>
                        <AlertDialogDescription>{t('item_types.delete_description')}</AlertDialogDescription>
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
