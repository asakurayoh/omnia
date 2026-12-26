import { router } from '@inertiajs/react';
import { EllipsisIcon, PencilIcon, SaveIcon, Trash2Icon } from 'lucide-react';
import { useId, useState } from 'react';

import { DeleteDialog } from '@/components/delete-dialog';
import { WideChoices } from '@/components/filters/sort-fields';
import { ViewDialog, type ViewDialogTarget } from '@/components/filters/view-dialog';
import { Button } from '@/components/ui/button';
import { ButtonGroup } from '@/components/ui/button-group';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Field, FieldLabel } from '@/components/ui/field';
import { Select, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useTranslation } from '@/lib/i18n';
import type { SortedList } from '@/lib/sort-order';
import { lowercaseName } from '@/lib/text';
import type { AppliedFilters, ListViews, SavedView, TypeName } from '@/types';

type Props = {
    type: Pick<TypeName, 'plural'>;
    list: SortedList;
    views: ListViews;
    /** The filters of the list, which a new view keeps, and what their chips say. */
    applied: AppliedFilters;
    labels: string[];
    onChoose: (view: SavedView) => void;
};

/** The view of a list, joined to the menu that saves, renames and deletes them. */
export function ViewField({ type, list, views, applied, labels, onChoose }: Props) {
    const t = useTranslation();
    const id = useId();
    const [naming, setNaming] = useState<ViewDialogTarget | null>(null);
    const [deleting, setDeleting] = useState<SavedView | null>(null);
    const chosen = views.choices.find((view) => view.id === views.chosen);
    const choices = views.choices.map((view) => ({ value: view.id, label: view.name }));
    const plural = lowercaseName(type.plural.trim());

    return (
        <Field>
            <FieldLabel id={id}>{t('views.view')}</FieldLabel>
            <ButtonGroup className="w-full">
                <Select<string>
                    value={chosen?.id ?? null}
                    items={choices}
                    disabled={choices.length === 0}
                    onValueChange={(value) => {
                        const view = views.choices.find((view) => view.id === value);
                        if (view) onChoose(view);
                    }}
                >
                    <SelectTrigger aria-labelledby={id} className="min-w-0 flex-1">
                        <SelectValue placeholder={t('views.choose')} className="block truncate" />
                    </SelectTrigger>
                    <WideChoices choices={choices} />
                </Select>
                <DropdownMenu>
                    <DropdownMenuTrigger
                        render={<Button variant="outline" size="icon" aria-label={t('views.actions')} />}
                    >
                        <EllipsisIcon />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align="end" className="w-52">
                        {chosen ? (
                            <>
                                <DropdownMenuItem onSelect={() => setNaming({ view: chosen })}>
                                    <PencilIcon />
                                    {t('views.rename')}
                                </DropdownMenuItem>
                                <DropdownMenuItem variant="destructive" onSelect={() => setDeleting(chosen)}>
                                    <Trash2Icon />
                                    {t('views.delete')}
                                </DropdownMenuItem>
                            </>
                        ) : labels.length > 0 ? (
                            <DropdownMenuItem onSelect={() => setNaming({ list, filters: applied, labels })}>
                                <SaveIcon />
                                {t('views.save_as')}
                            </DropdownMenuItem>
                        ) : (
                            <DropdownMenuItem disabled className="data-[disabled]:opacity-100">
                                <span className="text-muted-foreground">{t('views.none_to_save')}</span>
                            </DropdownMenuItem>
                        )}
                    </DropdownMenuContent>
                </DropdownMenu>
            </ButtonGroup>
            <ViewDialog target={naming} onClose={() => setNaming(null)} />
            <DeleteDialog
                target={deleting}
                title={({ name }) => t('views.delete_title', { name })}
                description={() => t(list.entity_type_id ? 'views.delete_entities' : 'views.delete_items', { plural })}
                overForm
                onOpenChange={(open) => !open && setDeleting(null)}
                onConfirm={({ id }) =>
                    router.delete(`/saved-views/${id}`, { preserveScroll: true, preserveState: true })
                }
            />
        </Field>
    );
}
