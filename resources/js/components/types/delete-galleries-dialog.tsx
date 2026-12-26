import { DeleteDialog } from '@/components/delete-dialog';
import type { DeletedGallery } from '@/lib/deleted-galleries';
import { useTranslation } from '@/lib/i18n';

/**
 * Asks before saving properties without galleries that have images, over their form, which Cancel goes back to. The
 * dialog is open while `deleted` has some.
 */
export function DeleteGalleriesDialog({
    deleted,
    onClose,
    onConfirm,
}: {
    deleted: DeletedGallery[] | null;
    onClose: () => void;
    onConfirm: () => void;
}) {
    const t = useTranslation();

    return (
        <DeleteDialog
            target={deleted}
            title={(galleries) =>
                galleries.length === 1
                    ? t('properties.delete_gallery_title', { name: galleries[0].property.label })
                    : t('properties.delete_gallery_title_several')
            }
            description={(galleries) =>
                [
                    ...galleries.map(({ property, count }) =>
                        t(`properties.delete_gallery_${count === 1 ? 'one' : 'other'}`, {
                            count,
                            name: property.label,
                        }),
                    ),
                    t('properties.delete_gallery_final'),
                ].join(' ')
            }
            confirmLabel={t('properties.delete_values_confirm')}
            overForm
            onOpenChange={(open) => !open && onClose()}
            onConfirm={onConfirm}
        />
    );
}
