import { type FormEvent, useId } from 'react';

import { FilterLabel } from '@/components/filters/filter-chip';
import { FormDialogBody, FormDialogContent, FormDialogFooter } from '@/components/form-dialog';
import { SaveButton } from '@/components/save-button';
import { Button } from '@/components/ui/button';
import { Dialog, DialogClose } from '@/components/ui/dialog';
import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useForm } from '@/hooks/use-form';
import { useRetained } from '@/hooks/use-retained';
import { useShake } from '@/hooks/use-shake';
import { useTranslation } from '@/lib/i18n';
import type { SortedList } from '@/lib/sort-order';
import { bodyContainer } from '@/lib/utils';
import type { AppliedFilters, SavedView } from '@/types';

/** The view to rename, or what a new one keeps: the filters of a list, and what their chips say. */
export type ViewDialogTarget = { view: SavedView } | { list: SortedList; filters: AppliedFilters; labels: string[] };

type Props = { target: ViewDialogTarget | null; onClose: () => void };

/** Names a view, a new one or one to rename; open while there is a target. */
export function ViewDialog({ target, onClose }: Props) {
    const t = useTranslation();
    const shown = useRetained(target);

    return (
        <Dialog open={!!target} onOpenChange={(open) => !open && onClose()} container={bodyContainer()}>
            {shown && (
                <FormDialogContent
                    title={'view' in shown ? t('views.rename_title', { name: shown.view.name }) : t('views.save_title')}
                >
                    <ViewForm target={shown} onSaved={onClose} />
                </FormDialogContent>
            )}
        </Dialog>
    );
}

function ViewForm({ target, onSaved }: { target: ViewDialogTarget; onSaved: () => void }) {
    const t = useTranslation();
    const id = useId();
    const { shake, ...shaking } = useShake();
    const renamed = 'view' in target ? target.view : undefined;
    const form = useForm({ name: renamed?.name ?? '' });
    const { filters: filtersError } = form.errors as Record<string, string | undefined>;

    const submit = (event: FormEvent) => {
        event.preventDefault();
        const options = { preserveScroll: true, preserveState: true, onSuccess: onSaved, onError: shake };
        if ('view' in target) form.put(`/saved-views/${target.view.id}`, options);
        else {
            form.transform((data) => ({ ...data, ...target.list, filters: target.filters }));
            form.post('/saved-views', options);
        }
    };

    return (
        <form onSubmit={submit} className="flex min-h-0 flex-1 flex-col">
            <FormDialogBody>
                <Field data-invalid={!!form.errors.name}>
                    <FieldLabel htmlFor={id} required>
                        {t('views.name')}
                    </FieldLabel>
                    <Input
                        id={id}
                        value={form.data.name}
                        onChange={(event) => form.setData('name', event.target.value)}
                        onFocus={(event) => event.target.select()}
                        maxLength={255}
                        autoComplete="off"
                        autoFocus
                        aria-required
                        aria-invalid={!!form.errors.name}
                    />
                    <FieldError>{t.message(form.errors.name)}</FieldError>
                </Field>
                {'labels' in target && (
                    <div role="group" aria-labelledby={`${id}-filters`} className="flex flex-col gap-3">
                        <span id={`${id}-filters`} className="text-sm font-medium">
                            {t('views.filters')}
                        </span>
                        <div className="flex flex-wrap gap-2">
                            {target.labels.map((label) => (
                                <FilterLabel key={label} label={label} />
                            ))}
                        </div>
                        <FieldError>{t.message(filtersError)}</FieldError>
                    </div>
                )}
            </FormDialogBody>
            <FormDialogFooter>
                <SaveButton processing={form.processing} changed={form.isDirty} shaking={shaking} />
                <DialogClose render={<Button type="button" variant="outline" />}>{t('common.cancel')}</DialogClose>
            </FormDialogFooter>
        </form>
    );
}
