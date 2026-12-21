import { type ManagedType, useTypeFamily } from '@/components/types/type-family';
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

/** What goes with the type: its properties and, for an item type, its items, of every user, if it has any. */
function description(type: ManagedType, t: Translate): string {
    const count = type.items_count ?? 0;
    if (count === 0) return t('types.delete_description');

    return count === 1
        ? t(`item_types.delete_description_item_${type.gender}`, { items: lowercaseName(type.singular) })
        : t('item_types.delete_description_items', { count, items: lowercaseName(type.plural) });
}

/** Asks before deleting a type, since its properties, and the items of an item type, go with it. */
export function DeleteTypeDialog({
    type,
    onOpenChange,
    onConfirm,
}: {
    type: ManagedType | null;
    onOpenChange: (open: boolean) => void;
    onConfirm: (type: ManagedType) => void;
}) {
    const t = useTranslation();
    const { texts } = useTypeFamily();
    const shown = useRetained(type);

    return (
        <AlertDialog
            open={!!type}
            onOpenChange={(open, details) => {
                if (!open && type && details.returnValue === 'confirm') onConfirm(type);
                onOpenChange(open);
            }}
        >
            {shown && (
                <AlertDialogContent>
                    <AlertDialogHeader>
                        <AlertDialogTitle>{t(`${texts}.delete_title`, { name: shown.plural })}</AlertDialogTitle>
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
