import { type FormEvent, useState } from 'react';
import { flushSync } from 'react-dom';

import { type ManagedType, useTypeFamily } from '@/components/types/type-family';
import {
    HeaderEditor,
    type HeaderDraft,
    headerErrors,
    headerFields,
    keyed,
    withoutEmptyTemplates,
} from '@/components/types/header-editor';
import { FormDialogBody, FormDialogContent, FormDialogFooter } from '@/components/form-dialog';
import { DeleteGalleriesDialog } from '@/components/types/delete-galleries-dialog';
import { DeleteLinkValuesDialog } from '@/components/types/delete-link-values-dialog';
import { RemoveFieldsDialog } from '@/components/types/remove-fields-dialog';
import { SortTitleEditor, type SortTitleDraft } from '@/components/types/sort-title-editor';
import { StopImagesDialog } from '@/components/types/stop-images-dialog';
import { TypeNameFields } from '@/components/types/type-name-fields';
import { LayoutEditor } from '@/components/types/layout-editor';
import { PropertyList, propertyDrafts, propertyFields } from '@/components/types/property-list';
import { Button } from '@/components/ui/button';
import { Dialog, DialogClose } from '@/components/ui/dialog';
import { useForm } from '@/hooks/use-form';
import { useRetained } from '@/hooks/use-retained';
import { useShake } from '@/hooks/use-shake';
import { useTranslation } from '@/lib/i18n';
import { type DeletedGallery, deletedGalleries } from '@/lib/deleted-galleries';
import { fieldsLeavingTypes } from '@/lib/entity-fields';
import { clearErrorsUnder, same } from '@/lib/field-errors';
import { defaultTemplates, withOwnType } from '@/lib/item-header';
import { layoutFields } from '@/lib/item-layout';
import { lostValues, type LostValues, refusedCounts } from '@/lib/link-values';
import { withShared } from '@/lib/shared-properties';
import { defaultLines, filledLines, newLine, sortTitleFields } from '@/lib/sort-title';
import { lowercaseName } from '@/lib/text';
import { keptRules, ruleDrafts, ruleFields } from '@/lib/type-rules';
import type { Property } from '@/types';

type DialogProps = {
    type: ManagedType | null;
    onOpenChange: (open: boolean) => void;
    onSaved: () => void;
};

/**
 * Step 1 of the wizard, alone, to rename a type. `imageCount` is how many entities of an entity type have an image,
 * which no longer allowing one deletes.
 */
export function EditNameDialog({ type, imageCount = 0, onOpenChange, onSaved }: DialogProps & { imageCount?: number }) {
    const t = useTranslation();
    const { texts } = useTypeFamily();
    const shown = useRetained(type);

    return (
        <Dialog open={!!type} onOpenChange={onOpenChange}>
            {shown && (
                <FormDialogContent
                    wide
                    title={t('types.definition_of', { name: shown.plural })}
                    description={t(`${texts}.definition_title`)}
                >
                    <NameForm key={shown.id} type={shown} imageCount={imageCount} onSaved={onSaved} />
                </FormDialogContent>
            )}
        </Dialog>
    );
}

function NameForm({ type, imageCount, onSaved }: { type: ManagedType; imageCount: number; onSaved: () => void }) {
    const t = useTranslation();
    const { path, recordOptions } = useTypeFamily();
    const { shake, ...shaking } = useShake();
    const form = useForm({
        singular: type.singular,
        plural: type.plural,
        gender: type.gender,
        slug: type.slug,
        ...(recordOptions ? { allows_image: type.allows_image, has_page: type.has_page } : {}),
    });
    /** How many images saving would delete, while the dialog asks about it. */
    const [imagesToDelete, setImagesToDelete] = useState<number | null>(null);

    const save = (accepted = 0) => {
        form.transform((data) => (accepted > 0 ? { ...data, delete_images: accepted } : data));
        form.put(`${path}/${type.id}`, {
            onSuccess: onSaved,
            onError: (errors) => {
                // Entities got an image since the page loaded, or since the confirmation: it asks with the server's
                // number, and nothing in the form is wrong.
                const { images } = errors as Record<string, string | undefined>;
                if (images) setImagesToDelete(Number(images));
                else shake();
            },
        });
    };

    const submit = (event: FormEvent) => {
        event.preventDefault();
        if (form.data.allows_image === false && imageCount > 0) setImagesToDelete(imageCount);
        else save();
    };

    return (
        <form onSubmit={submit} className="flex min-h-0 flex-1 flex-col">
            <FormDialogBody>
                <TypeNameFields value={form.data} onChange={form.setData} errors={form.errors} autoFill={false} />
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
            <StopImagesDialog
                count={imagesToDelete}
                type={type}
                onClose={() => setImagesToDelete(null)}
                onConfirm={() => save(imagesToDelete ?? 0)}
            />
        </form>
    );
}

/**
 * Step 2 of the wizard, alone, to change the properties of a type. `valueCounts` gives, by property id, how many items
 * or entities have a value for it.
 */
export function EditPropertiesDialog({
    type,
    valueCounts,
    onOpenChange,
    onSaved,
}: DialogProps & { valueCounts?: Record<string, number> }) {
    const t = useTranslation();
    const { texts } = useTypeFamily();
    const shown = useRetained(type);

    return (
        <Dialog open={!!type} onOpenChange={onOpenChange}>
            {shown && (
                <FormDialogContent
                    wide
                    title={t('types.properties_of', { name: shown.plural })}
                    description={t(`${texts}.properties_title`)}
                >
                    <PropertiesForm key={shown.id} type={shown} valueCounts={valueCounts} onSaved={onSaved} />
                </FormDialogContent>
            )}
        </Dialog>
    );
}

/** What saving the properties takes away, once the user accepted it. */
type AcceptedLosses = {
    /** The values associated with entities. */
    values?: LostValues[];
    /** The galleries, with their images. */
    galleries?: DeletedGallery[];
    /** The properties that leave the types that show them. */
    removed?: Property[];
};

function PropertiesForm({
    type,
    valueCounts,
    onSaved,
}: {
    type: ManagedType;
    valueCounts?: Record<string, number>;
    onSaved: () => void;
}) {
    const t = useTranslation();
    const { path, links, sharing, showingTypes = {} } = useTypeFamily();
    const { shake, ...shaking } = useShake();
    const form = useForm({ properties: propertyDrafts(type.properties), validation: ruleDrafts(type.validation) });
    // What is common to the types of a shared property is saved on its own, at once: only the rest is the form's.
    const properties = withShared(form.data.properties, sharing?.properties);
    // Saving leaves out what no longer fits the properties, and the form says so.
    const validation = ruleFields(keptRules(form.data.validation, properties), properties);
    const saved = propertyDrafts(type.properties);
    const isDirty =
        !same(propertyFields(properties), propertyFields(saved)) ||
        !same(validation, ruleFields(type.validation ?? [], saved));
    /** The values associated with entities that saving would delete, while the dialog asks about them. */
    const [toDelete, setToDelete] = useState<LostValues[] | null>(null);
    /** The properties that saving would take out of the types that show them, while the dialog asks about them. */
    const [toRemove, setToRemove] = useState<Property[] | null>(null);
    /** The images that saving would delete with their galleries, while the dialog asks about them. */
    const [toDeleteImages, setToDeleteImages] = useState<DeletedGallery[] | null>(null);
    /** What is already accepted, while a dialog asks about something else. */
    const [accepted, setAccepted] = useState<AcceptedLosses>({});
    const lostWith = (counts?: Record<string, number>) =>
        lostValues(type.properties, properties, { ...links?.linkValueCounts, ...counts });
    const deletedWith = (counts?: Record<string, number>) =>
        deletedGalleries(type.properties, properties, { ...links?.imageCounts, ...counts });

    const save = (losses: AcceptedLosses = {}) => {
        const { values = [], galleries = [], removed = [] } = losses;
        const counted = (deletions: { property: Property; count: number }[]) =>
            deletions.map(({ property, count }) => ({ property: property.id, count }));
        setAccepted(losses);
        form.transform((data) => ({
            properties: propertyFields(data.properties),
            validation,
            ...(values.length > 0 ? { delete_values: counted(values) } : {}),
            ...(galleries.length > 0 ? { delete_images: counted(galleries) } : {}),
            ...(removed.length > 0 ? { remove_fields: removed.map(({ id }) => id) } : {}),
        }));
        form.put(`${path}/${type.id}/properties`, {
            onSuccess: onSaved,
            onError: (errors) => {
                // Items or entities got such values or images since the page loaded, or since the confirmation, or
                // nothing asked about them yet: it asks with the server's numbers, and nothing in the form is wrong.
                const refused = refusedCounts(errors);
                const refusedImages = refusedCounts(errors, 'images');
                // Types show such a field since: the page has just received their names.
                const shown = type.properties.filter(({ id }) => `shown_fields.${id}` in errors);
                if (Object.keys(refused).length > 0) {
                    setToDelete(lostWith(refused));
                } else if (Object.keys(refusedImages).length > 0) {
                    setToDeleteImages(deletedWith(refusedImages));
                } else if (shown.length > 0) {
                    setToRemove([...removed, ...shown]);
                } else {
                    shake();
                }
            },
        });
    };

    const submit = (event: FormEvent) => {
        event.preventDefault();

        if (form.data.properties.length === 0) {
            form.setError('properties', 'errors.properties_required');
            shake();
            return;
        }

        const lost = lostWith();
        const deleted = deletedWith();
        setAccepted({});
        const leaving = fieldsLeavingTypes(type.properties, properties, showingTypes);
        // The server then asks about the others too, if it must.
        if (lost.length > 0) setToDelete(lost);
        else if (deleted.length > 0) setToDeleteImages(deleted);
        else if (leaving.length > 0) setToRemove(leaving);
        else save();
    };

    return (
        <form onSubmit={submit} className="flex min-h-0 flex-1 flex-col">
            <FormDialogBody>
                <PropertyList
                    typeName={type.plural}
                    saved={type}
                    valueCounts={valueCounts}
                    properties={properties}
                    rules={form.data.validation}
                    onChange={(properties, validation) => {
                        form.setData({ properties, validation });
                        for (const path of ['properties', 'validation']) clearErrorsUnder(form, path);
                    }}
                    errors={form.errors}
                    onRefusalSeen={() => form.clearErrors()}
                />
            </FormDialogBody>
            <FormDialogFooter>
                <Button
                    type="submit"
                    disabled={form.processing || !isDirty}
                    className={shaking.className}
                    onAnimationEnd={shaking.onAnimationEnd}
                >
                    {t('common.save')}
                </Button>
                <DialogClose render={<Button type="button" variant="outline" />}>{t('common.cancel')}</DialogClose>
            </FormDialogFooter>
            <DeleteLinkValuesDialog
                lost={toDelete}
                type={type}
                onClose={() => setToDelete(null)}
                onConfirm={() => save({ ...accepted, values: toDelete ?? [] })}
            />
            <DeleteGalleriesDialog
                deleted={toDeleteImages}
                onClose={() => setToDeleteImages(null)}
                onConfirm={() => save({ ...accepted, galleries: toDeleteImages ?? [] })}
            />
            <RemoveFieldsDialog
                leaving={toRemove}
                onClose={() => setToRemove(null)}
                onConfirm={() => save({ ...accepted, removed: toRemove ?? [] })}
            />
        </form>
    );
}

/** Step 3 of the wizard, alone, to change how the items or the entities of a type present themselves. */
export function EditHeaderDialog({ type, onOpenChange, onSaved }: DialogProps) {
    const t = useTranslation();
    const { texts } = useTypeFamily();
    const shown = useRetained(type);

    return (
        <Dialog open={!!type} onOpenChange={onOpenChange}>
            {shown && (
                <FormDialogContent
                    extraWide
                    title={t('types.header_of', { name: shown.plural })}
                    description={t(`${texts}.header_description`)}
                >
                    <HeaderForm key={shown.id} type={shown} onSaved={onSaved} />
                </FormDialogContent>
            )}
        </Dialog>
    );
}

function HeaderForm({ type, onSaved }: { type: ManagedType; onSaved: () => void }) {
    const t = useTranslation();
    const { path } = useTypeFamily();
    const { shake, ...shaking } = useShake();
    // The editor references properties by id, which a renamed slug doesn't change.
    const properties = withOwnType(propertyDrafts(type.properties), type.id);
    // A type whose properties couldn't make a title has no template: once they can, it opens on the default ones.
    const [initial] = useState<HeaderDraft>(() => ({
        subtitle_position: type.header.subtitle_position,
        templates:
            type.header.templates.length > 0
                ? type.header.templates.map(keyed)
                : defaultTemplates(properties).map(keyed),
    }));
    const openedOnDefault = type.header.templates.length === 0 && initial.templates.length > 0;
    const form = useForm({ header: initial });
    form.transform((data) => ({ header: headerFields(data.header, properties) }));

    const submit = (event: FormEvent) => {
        event.preventDefault();

        // At once: the errors set next would clear with a change of the templates that they count.
        const header = withoutEmptyTemplates(form.data.header);
        flushSync(() => form.setData('header', header));
        const errors = headerErrors(header, properties);
        if (Object.keys(errors).length > 0) {
            form.setError(errors as typeof form.errors);
            shake();
            return;
        }

        form.put(`${path}/${type.id}/header`, { onSuccess: onSaved, onError: () => shake() });
    };

    return (
        <form onSubmit={submit} className="flex min-h-0 flex-1 flex-col">
            <FormDialogBody>
                <HeaderEditor
                    value={form.data.header}
                    onChange={(header) => form.setData('header', header)}
                    properties={properties}
                    singular={type.singular}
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

/** What the lists of a type are sorted by in the order of titles, which the wizard leaves to the title and the subtitle. */
export function EditSortTitleDialog({ type, onOpenChange, onSaved }: DialogProps) {
    const t = useTranslation();
    const shown = useRetained(type);

    return (
        <Dialog open={!!type} onOpenChange={onOpenChange}>
            {shown && (
                <FormDialogContent
                    title={t('types.sort_title_of', { name: shown.plural })}
                    description={t('types.sort_title_description', {
                        name: shown.plural,
                        names: lowercaseName(shown.plural),
                    })}
                >
                    <SortTitleForm key={shown.id} type={shown} onSaved={onSaved} />
                </FormDialogContent>
            )}
        </Dialog>
    );
}

function SortTitleForm({ type, onSaved }: { type: ManagedType; onSaved: () => void }) {
    const t = useTranslation();
    const { path } = useTypeFamily();
    const { shake, ...shaking } = useShake();
    const properties = withOwnType(propertyDrafts(type.properties), type.id);
    const saved = type.sort_title ?? [];
    const form = useForm<{ sort_title: SortTitleDraft }>(() => ({
        sort_title: {
            mode: saved.length > 0 ? 'custom' : 'default',
            lines: (saved.length > 0 ? saved : defaultLines(type.header.templates, properties)).map(newLine),
        },
    }));
    const { mode, lines } = form.data.sort_title;
    // What saving stores: no line is the title, then the subtitle.
    const kept = mode === 'custom' ? filledLines(lines) : [];
    const isDirty = !same(
        kept.map(({ properties }) => properties),
        saved,
    );

    const submit = (event: FormEvent) => {
        event.preventDefault();

        // The errors count the lines that are sent.
        if (mode === 'custom') form.setData('sort_title', { mode, lines: kept });
        form.transform(() => ({ sort_title: sortTitleFields(kept, properties) }));
        form.put(`${path}/${type.id}/sort-title`, { onSuccess: onSaved, onError: () => shake() });
    };

    return (
        <form onSubmit={submit} className="flex min-h-0 flex-1 flex-col">
            <FormDialogBody>
                <SortTitleEditor
                    value={form.data.sort_title}
                    onChange={(value) => {
                        form.setData('sort_title', value);
                        clearErrorsUnder(form, 'sort_title');
                    }}
                    properties={properties}
                    plural={type.plural}
                    errors={form.errors}
                />
            </FormDialogBody>
            <FormDialogFooter>
                <Button
                    type="submit"
                    disabled={form.processing || !isDirty}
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

/** Step 4 of the wizard, alone, to change which properties a card shows under its header, and where. */
export function EditLayoutDialog({ type, onOpenChange, onSaved }: DialogProps) {
    const t = useTranslation();
    const { texts } = useTypeFamily();
    const shown = useRetained(type);

    return (
        <Dialog open={!!type} onOpenChange={onOpenChange}>
            {shown && (
                <FormDialogContent
                    wide
                    title={t('types.layout_of', { name: shown.plural })}
                    description={t(`${texts}.layout_description`)}
                >
                    <LayoutForm key={shown.id} type={shown} onSaved={onSaved} />
                </FormDialogContent>
            )}
        </Dialog>
    );
}

function LayoutForm({ type, onSaved }: { type: ManagedType; onSaved: () => void }) {
    const t = useTranslation();
    const { path, emptyLayout, layoutField } = useTypeFamily();
    const { shake, ...shaking } = useShake();
    // The layout references properties by id, which a renamed slug doesn't change.
    const properties = propertyDrafts(type.properties);
    const form = useForm({ layout: type.layout ?? emptyLayout() });
    form.transform((data) => ({ layout: layoutField(layoutFields(data.layout, properties)) }));

    const submit = (event: FormEvent) => {
        event.preventDefault();
        form.put(`${path}/${type.id}/layout`, { onSuccess: onSaved, onError: () => shake() });
    };

    return (
        <form onSubmit={submit} className="flex min-h-0 flex-1 flex-col">
            <FormDialogBody>
                <LayoutEditor
                    value={form.data.layout}
                    onChange={(layout) => {
                        form.setData('layout', layout);
                        clearErrorsUnder(form, 'layout');
                    }}
                    properties={properties}
                    singular={type.singular}
                    gender={type.gender}
                    header={type.header}
                    errors={form.errors}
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
