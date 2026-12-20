import { useForm } from '@inertiajs/react';
import type { FormEvent } from 'react';

import {
    ItemTypeDialogBody,
    ItemTypeDialogContent,
    ItemTypeDialogFooter,
} from '@/components/item-types/item-type-dialog';
import { ItemTypeNameFields } from '@/components/item-types/item-type-name-fields';
import { propertiesError, PropertyList, propertyDrafts, propertyFields } from '@/components/item-types/property-list';
import { Button } from '@/components/ui/button';
import { Dialog, DialogClose } from '@/components/ui/dialog';
import { useRetained } from '@/hooks/use-retained';
import { useShake } from '@/hooks/use-shake';
import { useTranslation } from '@/lib/i18n';
import type { ItemType } from '@/types';

type DialogProps = {
    itemType: ItemType | null;
    onOpenChange: (open: boolean) => void;
    onSaved: () => void;
};

/** Step 1 of the wizard, alone, to rename an item type. */
export function EditNameDialog({ itemType, onOpenChange, onSaved }: DialogProps) {
    const t = useTranslation();
    const shown = useRetained(itemType);

    return (
        <Dialog open={!!itemType} onOpenChange={onOpenChange}>
            {shown && (
                <ItemTypeDialogContent
                    wide
                    title={t('item_types.definition_of', { name: shown.plural })}
                    description={t('item_types.definition_title')}
                >
                    <NameForm key={shown.id} itemType={shown} onSaved={onSaved} />
                </ItemTypeDialogContent>
            )}
        </Dialog>
    );
}

function NameForm({ itemType, onSaved }: { itemType: ItemType; onSaved: () => void }) {
    const t = useTranslation();
    const { shake, ...shaking } = useShake();
    const form = useForm({
        singular: itemType.singular,
        plural: itemType.plural,
        gender: itemType.gender,
        slug: itemType.slug,
    });

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.put(`/item-types/${itemType.id}`, { onSuccess: onSaved, onError: () => shake() });
    };

    return (
        <form onSubmit={submit} className="flex min-h-0 flex-1 flex-col">
            <ItemTypeDialogBody>
                <ItemTypeNameFields value={form.data} onChange={form.setData} errors={form.errors} autoFill={false} />
            </ItemTypeDialogBody>
            <ItemTypeDialogFooter>
                <Button
                    type="submit"
                    disabled={form.processing || !form.isDirty}
                    className={shaking.className}
                    onAnimationEnd={shaking.onAnimationEnd}
                >
                    {t('common.save')}
                </Button>
                <DialogClose render={<Button type="button" variant="outline" />}>{t('common.cancel')}</DialogClose>
            </ItemTypeDialogFooter>
        </form>
    );
}

/** Step 2 of the wizard, alone, to change the properties of an item type. */
export function EditPropertiesDialog({ itemType, onOpenChange, onSaved }: DialogProps) {
    const t = useTranslation();
    const shown = useRetained(itemType);

    return (
        <Dialog open={!!itemType} onOpenChange={onOpenChange}>
            {shown && (
                <ItemTypeDialogContent
                    wide
                    title={t('item_types.properties_of', { name: shown.plural })}
                    description={t('item_types.properties_title')}
                >
                    <PropertiesForm key={shown.id} itemType={shown} onSaved={onSaved} />
                </ItemTypeDialogContent>
            )}
        </Dialog>
    );
}

function PropertiesForm({ itemType, onSaved }: { itemType: ItemType; onSaved: () => void }) {
    const t = useTranslation();
    const { shake, ...shaking } = useShake();
    const form = useForm({ properties: propertyDrafts(itemType.properties) });
    form.transform((data) => ({ properties: propertyFields(data.properties) }));

    const submit = (event: FormEvent) => {
        event.preventDefault();

        if (form.data.properties.length === 0) {
            form.setError('properties', 'errors.properties_required');
            shake();
            return;
        }

        form.put(`/item-types/${itemType.id}/properties`, { onSuccess: onSaved, onError: () => shake() });
    };

    return (
        <form onSubmit={submit} className="flex min-h-0 flex-1 flex-col">
            <ItemTypeDialogBody>
                <PropertyList
                    properties={form.data.properties}
                    onChange={(properties) => {
                        form.setData('properties', properties);
                        form.clearErrors();
                    }}
                    error={propertiesError(form.errors)}
                />
            </ItemTypeDialogBody>
            <ItemTypeDialogFooter>
                <Button
                    type="submit"
                    disabled={form.processing || !form.isDirty}
                    className={shaking.className}
                    onAnimationEnd={shaking.onAnimationEnd}
                >
                    {t('common.save')}
                </Button>
                <DialogClose render={<Button type="button" variant="outline" />}>{t('common.cancel')}</DialogClose>
            </ItemTypeDialogFooter>
        </form>
    );
}
