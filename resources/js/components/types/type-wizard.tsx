import { ArrowLeftIcon, ArrowRightIcon } from 'lucide-react';
import { type FormEvent, useState } from 'react';
import { flushSync } from 'react-dom';

import { FormDialogBody, FormDialogContent, FormDialogFooter } from '@/components/form-dialog';
import {
    HeaderEditor,
    type HeaderDraft,
    headerErrors,
    headerFields,
    keyed,
    withoutEmptyTemplates,
} from '@/components/types/header-editor';
import { emptyName, TypeNameFields } from '@/components/types/type-name-fields';
import { LayoutEditor } from '@/components/types/layout-editor';
import { PropertyList, propertyFields } from '@/components/types/property-list';
import { useTypeFamily } from '@/components/types/type-family';
import { Button } from '@/components/ui/button';
import { Dialog, DialogClose } from '@/components/ui/dialog';
import { useForm } from '@/hooks/use-form';
import { useShake } from '@/hooks/use-shake';
import { useTranslation } from '@/lib/i18n';
import { fieldChoices } from '@/lib/entity-fields';
import { clearErrorsUnder } from '@/lib/field-errors';
import { pruneTemplates } from '@/lib/item-header';
import { keepLayout, layoutFields } from '@/lib/item-layout';
import { propertiesErrorFields } from '@/lib/property-errors';
import { withShared } from '@/lib/shared-properties';
import { keptRules, type RuleDraft, ruleFields } from '@/lib/type-rules';
import type { TypeName, PropertyDraft } from '@/types';

type Props = {
    open: boolean;
    onOpenChange: (open: boolean) => void;
    onCreated: () => void;
};

const nameFields: (keyof TypeName)[] = ['singular', 'plural', 'gender', 'slug'];

/**
 * Creates a type step by step. Each step is a set of fields that also opens alone to edit the type, so a new
 * step is one more entry in `steps` and one more panel.
 */
export function TypeWizard({ open, onOpenChange, onCreated }: Props) {
    // A new key once the dialog has closed starts the next type from an empty first step.
    const [round, setRound] = useState(0);

    return (
        // Escape or a click outside would lose every step typed so far.
        <Dialog
            open={open}
            onOpenChange={onOpenChange}
            onOpenChangeComplete={(opened) => !opened && setRound(round + 1)}
            dismissible={false}
        >
            <WizardForm key={round} onCreated={onCreated} />
        </Dialog>
    );
}

function WizardForm({ onCreated }: Pick<Props, 'onCreated'>) {
    const t = useTranslation();
    const family = useTypeFamily();
    const { path, texts } = family;
    const { shake, ...shaking } = useShake();
    const [step, setStep] = useState(0);
    const form = useForm('post', path, {
        ...emptyName,
        ...(family.recordOptions ? { allows_image: false, has_page: false } : {}),
        properties: [] as PropertyDraft[],
        validation: [] as RuleDraft[],
        // Set on the way to step 3, from the properties of step 2.
        header: null as HeaderDraft | null,
        // By the keys of the properties' rows, so that it survives renaming a slug or going back a step.
        layout: family.emptyLayout(),
    });
    // What a shared property has in common with other types may change on the way.
    const properties = withShared(form.data.properties, family.sharing?.properties);
    form.transform((data) => ({
        ...data,
        properties: propertyFields(properties),
        validation: ruleFields(keptRules(data.validation, properties), properties),
        header: data.header ? headerFields(data.header, properties) : undefined,
        layout: family.layoutField(layoutFields(data.layout, properties)),
    }));

    // Each step has a title for the dialog's header and a short name for the buttons that lead to it.
    const steps = [
        { title: t(`${texts}.definition_title`), name: t('types.definition') },
        { title: t(`${texts}.properties_title`), name: t('types.properties') },
        { title: t(`${texts}.header_title`), name: t('types.header') },
        { title: t(`${texts}.layout_title`), name: t('types.layout') },
    ];
    // The steps whose purpose takes a sentence, under the step's line.
    const purposes: Partial<Record<number, string>> = {
        2: t(`${texts}.header_description`),
        3: t(`${texts}.layout_description`),
    };
    const last = step === steps.length - 1;
    const stepLine = t('common.step', { step: step + 1, total: steps.length, name: steps[step].title });

    const submit = (event: FormEvent) => {
        event.preventDefault();

        if (step === 0) {
            // The server checks the name now, without the properties that come next. Without a timeout, a second
            // click right after fixing an error isn't held back by the debounce meant for typing.
            form.setValidationTimeout(0).validate({
                only: nameFields,
                onPrecognitionSuccess: () => setStep(1),
                onValidationError: () => shake(),
            });
            return;
        }

        const { header } = form.data;

        if (step === 1) {
            if (properties.length === 0) {
                form.setError('properties', 'errors.properties_required');
                shake();
                return;
            }

            // Step 3 keeps its templates, without what the properties no longer allow, or starts from the default.
            form.setData('header', {
                subtitle_position: header?.subtitle_position ?? 'below',
                templates: pruneTemplates(
                    header?.templates ?? [],
                    properties,
                    keyed,
                    fieldChoices(family.links?.entityTypes),
                ),
            });
            setStep(2);
            return;
        }

        if (step === 2) {
            // At once: the errors set next would clear with a change of the templates that they count.
            const kept = header && withoutEmptyTemplates(header);
            flushSync(() => form.setData('header', kept));
            const errors = kept ? headerErrors(kept, properties) : {};
            if (Object.keys(errors).length > 0) {
                form.setError(errors as typeof form.errors);
                shake();
                return;
            }

            // Step 4 keeps where the properties are, without those deleted since; new ones are available. The fields of
            // their entities stay too, as long as the properties offer them.
            form.setData('layout', keepLayout(form.data.layout, properties, fieldChoices(family.links?.entityTypes)));
            setStep(3);
            return;
        }

        form.submit({
            onSuccess: onCreated,
            onError: (errors) => {
                const fields = Object.keys(errors);
                if (nameFields.some((field) => fields.includes(field))) setStep(0);
                else if (propertiesErrorFields(errors).length > 0) setStep(1);
                else if (fields.some((field) => field.startsWith('header'))) setStep(2);
                shake();
            },
        });
    };

    return (
        <FormDialogContent
            wide
            extraWide={step === 2}
            title={t(`${texts}.new`)}
            description={
                purposes[step] ? (
                    <>
                        <span className="block">{stepLine}</span>
                        <span className="block">{purposes[step]}</span>
                    </>
                ) : (
                    stepLine
                )
            }
        >
            <form onSubmit={submit} className="flex min-h-0 flex-1 flex-col">
                <FormDialogBody>
                    {step === 0 && (
                        <TypeNameFields
                            value={form.data}
                            onChange={(name) => form.setData((data) => ({ ...data, ...name }))}
                            errors={form.errors}
                            autoFill
                        />
                    )}
                    {step === 1 && (
                        <PropertyList
                            typeName={form.data.plural}
                            properties={properties}
                            rules={form.data.validation}
                            onChange={(properties, validation) => {
                                form.setData((data) => ({ ...data, properties, validation }));
                                for (const path of ['properties', 'validation']) clearErrorsUnder(form, path);
                            }}
                            errors={form.errors}
                            onRefusalSeen={() => form.clearErrors()}
                        />
                    )}
                    {step === 2 && form.data.header && (
                        <HeaderEditor
                            value={form.data.header}
                            onChange={(header) => form.setData('header', header)}
                            properties={properties}
                            singular={form.data.singular}
                            errors={form.errors}
                        />
                    )}
                    {step === 3 && form.data.header && (
                        <LayoutEditor
                            value={form.data.layout}
                            onChange={(layout) => {
                                form.setData('layout', layout);
                                clearErrorsUnder(form, 'layout');
                            }}
                            properties={properties}
                            singular={form.data.singular}
                            gender={form.data.gender}
                            header={form.data.header}
                            errors={form.errors}
                        />
                    )}
                </FormDialogBody>
                <FormDialogFooter steps>
                    {step > 0 ? (
                        <Button
                            type="button"
                            variant="outline"
                            className="sm:mr-auto"
                            onClick={() => setStep(step - 1)}
                        >
                            <ArrowLeftIcon />
                            {steps[step - 1].name}
                        </Button>
                    ) : (
                        <DialogClose render={<Button type="button" variant="outline" className="sm:mr-auto" />}>
                            {t('common.cancel')}
                        </DialogClose>
                    )}
                    <Button
                        type="submit"
                        disabled={form.processing || form.validating}
                        className={shaking.className}
                        onAnimationEnd={shaking.onAnimationEnd}
                    >
                        {last ? t('types.create') : steps[step + 1].name}
                        {!last && <ArrowRightIcon data-icon="inline-end" />}
                    </Button>
                </FormDialogFooter>
            </form>
        </FormDialogContent>
    );
}
