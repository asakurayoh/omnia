import { useForm } from '@inertiajs/react';
import { type FormEvent, useState } from 'react';

import {
    HeaderEditor,
    type HeaderDraft,
    headerErrors,
    headerFields,
    keyed,
} from '@/components/item-types/header-editor';
import { FormDialogBody, FormDialogContent, FormDialogFooter } from '@/components/form-dialog';
import { ItemTypeNameFields } from '@/components/item-types/item-type-name-fields';
import { PropertyList, propertyDrafts, propertyFields } from '@/components/item-types/property-list';
import { Button } from '@/components/ui/button';
import { Dialog, DialogClose } from '@/components/ui/dialog';
import { useRetained } from '@/hooks/use-retained';
import { useShake } from '@/hooks/use-shake';
import { useTranslation } from '@/lib/i18n';
import { defaultTemplates } from '@/lib/item-header';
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
                <FormDialogContent
                    wide
                    title={t('item_types.definition_of', { name: shown.plural })}
                    description={t('item_types.definition_title')}
                >
                    <NameForm key={shown.id} itemType={shown} onSaved={onSaved} />
                </FormDialogContent>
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
            <FormDialogBody>
                <ItemTypeNameFields value={form.data} onChange={form.setData} errors={form.errors} autoFill={false} />
            </FormDialogBody>
            <FormDialogFooter>
                <Button
                    type="submit"
                    disabled={form.processing || !form.isDirty}
                    className={shaking.className}
                    onAnimationEnd={shaking.onAnimationEnd}
                >
                    {t('common.save')}
                </Button>
                <DialogClose render={<Button type="button" variant="outline" />}>{t('common.cancel')}</DialogClose>
            </FormDialogFooter>
        </form>
    );
}

/**
 * Step 2 of the wizard, alone, to change the properties of an item type. `itemCounts` gives, by property id, how many
 * items have a value for it.
 */
export function EditPropertiesDialog({
    itemType,
    itemCounts,
    onOpenChange,
    onSaved,
}: DialogProps & { itemCounts: Record<string, number> }) {
    const t = useTranslation();
    const shown = useRetained(itemType);

    return (
        <Dialog open={!!itemType} onOpenChange={onOpenChange}>
            {shown && (
                <FormDialogContent
                    wide
                    title={t('item_types.properties_of', { name: shown.plural })}
                    description={t('item_types.properties_title')}
                >
                    <PropertiesForm key={shown.id} itemType={shown} itemCounts={itemCounts} onSaved={onSaved} />
                </FormDialogContent>
            )}
        </Dialog>
    );
}

function PropertiesForm({
    itemType,
    itemCounts,
    onSaved,
}: {
    itemType: ItemType;
    itemCounts: Record<string, number>;
    onSaved: () => void;
}) {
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
            <FormDialogBody>
                <PropertyList
                    saved={itemType}
                    itemCounts={itemCounts}
                    properties={form.data.properties}
                    onChange={(properties) => {
                        form.setData('properties', properties);
                        form.clearErrors();
                    }}
                    errors={form.errors}
                    onRefusalSeen={() => form.clearErrors()}
                />
            </FormDialogBody>
            <FormDialogFooter>
                <Button
                    type="submit"
                    disabled={form.processing || !form.isDirty}
                    className={shaking.className}
                    onAnimationEnd={shaking.onAnimationEnd}
                >
                    {t('common.save')}
                </Button>
                <DialogClose render={<Button type="button" variant="outline" />}>{t('common.cancel')}</DialogClose>
            </FormDialogFooter>
        </form>
    );
}

/** Step 3 of the wizard, alone, to change how the items of a type present themselves. */
export function EditHeaderDialog({ itemType, onOpenChange, onSaved }: DialogProps) {
    const t = useTranslation();
    const shown = useRetained(itemType);

    return (
        <Dialog open={!!itemType} onOpenChange={onOpenChange}>
            {shown && (
                <FormDialogContent
                    wide
                    title={t('item_types.header_of', { name: shown.plural })}
                    description={t('item_types.header_title')}
                >
                    <HeaderForm key={shown.id} itemType={shown} onSaved={onSaved} />
                </FormDialogContent>
            )}
        </Dialog>
    );
}

function HeaderForm({ itemType, onSaved }: { itemType: ItemType; onSaved: () => void }) {
    const t = useTranslation();
    const { shake, ...shaking } = useShake();
    // The editor references properties by id, which a renamed slug doesn't change.
    const properties = propertyDrafts(itemType.properties);
    // A type whose properties couldn't make a title has no template: once they can, it opens on the default ones.
    const [initial] = useState<HeaderDraft>(() => ({
        subtitle_position: itemType.header.subtitle_position,
        templates:
            itemType.header.templates.length > 0
                ? itemType.header.templates.map(keyed)
                : defaultTemplates(properties).map(keyed),
    }));
    const openedOnDefault = itemType.header.templates.length === 0 && initial.templates.length > 0;
    const form = useForm({ header: initial });
    form.transform((data) => ({ header: headerFields(data.header, properties) }));

    const submit = (event: FormEvent) => {
        event.preventDefault();

        const errors = headerErrors(form.data.header, properties);
        if (Object.keys(errors).length > 0) {
            form.setError(errors as typeof form.errors);
            shake();
            return;
        }

        form.put(`/item-types/${itemType.id}/header`, { onSuccess: onSaved, onError: () => shake() });
    };

    return (
        <form onSubmit={submit} className="flex min-h-0 flex-1 flex-col">
            <FormDialogBody>
                <HeaderEditor
                    value={form.data.header}
                    onChange={(header) => {
                        form.setData('header', header);
                        form.clearErrors();
                    }}
                    properties={properties}
                    singular={itemType.singular}
                    errors={form.errors}
                />
            </FormDialogBody>
            <FormDialogFooter>
                <Button
                    type="submit"
                    disabled={form.processing || !(form.isDirty || openedOnDefault)}
                    className={shaking.className}
                    onAnimationEnd={shaking.onAnimationEnd}
                >
                    {t('common.save')}
                </Button>
                <DialogClose render={<Button type="button" variant="outline" />}>{t('common.cancel')}</DialogClose>
            </FormDialogFooter>
        </form>
    );
}
