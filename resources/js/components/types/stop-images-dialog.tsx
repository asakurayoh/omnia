import { DeleteDialog } from '@/components/delete-dialog';
import { useTranslation } from '@/lib/i18n';
import { lowercaseName } from '@/lib/text';
import type { TypeName } from '@/types';

/**
 * Asks before an entity type stops allowing an image, over its form, which Cancel goes back to. `count` is how many of
 * its entities have one, deleted with the option; the dialog is open while there is a count.
 */
export function StopImagesDialog({
    count,
    type,
    onClose,
    onConfirm,
}: {
    count: number | null;
    type: TypeName;
    onClose: () => void;
    onConfirm: () => void;
}) {
    const t = useTranslation();

    return (
        <DeleteDialog
            target={count}
            title={() => t('entity_types.stop_images_title', { name: type.plural })}
            description={(images) =>
                images === 1
                    ? t(`entity_types.stop_images_one_${type.gender}`, { name: lowercaseName(type.singular) })
                    : t('entity_types.stop_images_other', { count: images, name: lowercaseName(type.plural) })
            }
            confirmLabel={t('entity_types.stop_images_confirm')}
            overForm
            onOpenChange={(open) => !open && onClose()}
            onConfirm={onConfirm}
        />
    );
}
