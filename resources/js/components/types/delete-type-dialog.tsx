import { DeleteDialog } from '@/components/delete-dialog';
import { type ManagedType, useTypeFamily } from '@/components/types/type-family';
import { type Translate, useTranslation } from '@/lib/i18n';
import { lowercaseName } from '@/lib/text';

/** What goes with the type: its properties and its items, of every user, or its entities, if it has any. */
function description(type: ManagedType, t: Translate): string {
    const count = type.items_count ?? type.entities_count ?? 0;
    if (count === 0) return t('types.delete_description');

    return count === 1
        ? t(`types.delete_description_one_${type.gender}`, { name: lowercaseName(type.singular) })
        : t('types.delete_description_other', { count, name: lowercaseName(type.plural) });
}

/** Asks before deleting a type, since its properties, and its items or its entities, go with it. */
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

    return (
        <DeleteDialog
            target={type}
            title={({ plural }) => t(`${texts}.delete_title`, { name: plural })}
            description={(shown) => description(shown, t)}
            onOpenChange={onOpenChange}
            onConfirm={onConfirm}
        />
    );
}
