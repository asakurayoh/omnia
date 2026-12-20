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
import { type Translate, useTranslation } from '@/lib/i18n';
import { lowercaseName } from '@/lib/text';
import type { ItemType } from '@/types';

/** What goes with the type: its properties, and its items, of every user, if it has any. */
function description(itemType: ItemType, t: Translate): string {
    const count = itemType.items_count ?? 0;
    if (count === 0) return t('item_types.delete_description');

    return count === 1
        ? t(`item_types.delete_description_item_${itemType.gender}`, { items: lowercaseName(itemType.singular) })
        : t('item_types.delete_description_items', { count, items: lowercaseName(itemType.plural) });
}

/** Asks before deleting an item type, since its properties and its items go with it. */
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
                        <AlertDialogDescription>{description(shown, t)}</AlertDialogDescription>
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
