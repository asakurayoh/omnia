import { DeleteDialog } from '@/components/delete-dialog';
import { useTypeFamily } from '@/components/types/type-family';
import { useTranslation } from '@/lib/i18n';
import type { Property } from '@/types';

/**
 * Asks before saving the properties of an entity type without those that the headers of item types show, over their
 * form, which Cancel goes back to. The dialog is open while `leaving` has properties.
 */
export function RemoveFieldsDialog({
    leaving,
    onClose,
    onConfirm,
}: {
    leaving: Property[] | null;
    onClose: () => void;
    onConfirm: () => void;
}) {
    const t = useTranslation();
    const { fieldItemTypes = {} } = useTypeFamily();

    const sentence = ({ id, label }: Property) => {
        const names = fieldItemTypes[id] ?? [];

        return t(`entity_fields.remove_${names.length === 1 ? 'one' : 'other'}`, { name: label, names: t.list(names) });
    };

    return (
        <DeleteDialog
            target={leaving}
            title={(properties) =>
                properties.length === 1
                    ? t('entity_fields.remove_title', { name: properties[0].label })
                    : t('entity_fields.remove_title_several')
            }
            description={(properties) => properties.map(sentence).join(' ')}
            confirmLabel={t('entity_fields.remove_confirm')}
            overForm
            onOpenChange={(open) => !open && onClose()}
            onConfirm={onConfirm}
        />
    );
}
