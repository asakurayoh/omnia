import { itemTitle } from '@/components/items/item-title';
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
import type { Item, ItemType } from '@/types';

export type DeleteItemTarget = { item: Item; itemType: ItemType };

/** Asks before deleting an item from the collection. */
export function DeleteItemDialog({
    target,
    onOpenChange,
    onConfirm,
}: {
    target: DeleteItemTarget | null;
    onOpenChange: (open: boolean) => void;
    onConfirm: (target: DeleteItemTarget) => void;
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
                        <AlertDialogTitle>
                            {t('items.delete_title', { name: itemTitle(shown.itemType, shown.item.values, t) })}
                        </AlertDialogTitle>
                        <AlertDialogDescription>{t('items.delete_description')}</AlertDialogDescription>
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
