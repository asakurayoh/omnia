import { DeleteDialog } from '@/components/delete-dialog';
import { useTypeFamily } from '@/components/types/type-family';
import { useTranslation } from '@/lib/i18n';
import type { LostValues } from '@/lib/link-values';
import { lowercaseName } from '@/lib/text';
import type { TypeName } from '@/types';

/**
 * Asks before saving properties that no longer fit the values associated with their entities, over their form, which
 * Cancel goes back to. The dialog is open while `lost` has properties.
 */
export function DeleteLinkValuesDialog({
    lost,
    type,
    onClose,
    onConfirm,
}: {
    lost: LostValues[] | null;
    type: Pick<TypeName, 'singular' | 'plural'>;
    onClose: () => void;
    onConfirm: () => void;
}) {
    const t = useTranslation();
    const { links } = useTypeFamily();

    const entitiesOf = ({ property }: LostValues) =>
        lowercaseName(links?.entityTypes.find(({ id }) => id === property.entity_type_id)?.plural ?? property.label);
    const sentence = (values: LostValues) =>
        t(`properties.delete_values_${values.count === 1 ? 'one' : 'other'}`, {
            count: values.count,
            label: values.property.link_value.label,
            entities: entitiesOf(values),
            items: lowercaseName(values.count === 1 ? type.singular : type.plural),
        });

    return (
        <DeleteDialog
            target={lost}
            title={(values) =>
                values.length === 1
                    ? t('properties.delete_values_title', {
                          label: values[0].property.link_value.label,
                          name: values[0].property.label,
                      })
                    : t('properties.delete_values_title_several')
            }
            description={(values) =>
                [
                    ...values.map(sentence),
                    t('properties.delete_values_kept', { entities: t.list([...new Set(values.map(entitiesOf))]) }),
                ].join(' ')
            }
            confirmLabel={t('properties.delete_values_confirm')}
            overForm
            onOpenChange={(open) => !open && onClose()}
            onConfirm={onConfirm}
        />
    );
}
