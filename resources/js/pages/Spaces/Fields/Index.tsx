import { Link } from '@inertiajs/react';
import { ChevronDownIcon, PlusIcon } from 'lucide-react';
import type { ReactElement } from 'react';

import { ConfirmDialog } from '@/components/confirm-dialog';
import { DeleteDialog } from '@/components/delete-dialog';
import { FieldKindCell, fieldLabel, FieldName, type ListedField } from '@/components/field-cells';
import { PageHeader } from '@/components/page-header';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { SortableTable } from '@/components/ui/sortable-table';
import { Actions } from '@/components/ui/table';
import { useSavedOrder } from '@/hooks/use-saved-order';
import { useTranslate } from '@/i18n';
import { SpaceLayout } from '@/layouts/space-layout';

interface TypeField extends ListedField {
    required: boolean;
    /** How many types use a shared field, in words, or `null` for a field that belongs to this type. */
    shared: string | null;
    link: string;
}

interface Props {
    /** The name of the type. */
    itemType: string;
    fields: TypeField[];
    links: { create: string; addShared: string; order: string };
}

export default function Index({ itemType, fields, links }: Props) {
    const t = useTranslate();
    const [order, setOrder] = useSavedOrder(
        fields.map(({ id }) => id),
        links.order,
        'fields',
    );

    return (
        <div className="flex flex-col gap-6">
            <PageHeader
                eyebrow={itemType}
                title={t('Fields')}
                count={fields.length}
                action={<AddField create={links.create} addShared={links.addShared} />}
            />
            <SortableTable
                label={t('Fields')}
                columns={[t('Name'), t('Kind'), t('Required'), t('Actions')]}
                rows={fields
                    .toSorted((a, b) => order.indexOf(a.id) - order.indexOf(b.id))
                    .map((field) => {
                        const name = fieldLabel(field, fields);

                        return {
                            key: field.id,
                            name,
                            cells: [
                                <FieldName field={field}>
                                    {field.shared && <Badge className="mt-1">{field.shared}</Badge>}
                                </FieldName>,
                                <FieldKindCell field={field} />,
                                field.required ? t('Yes') : t('No'),
                                <Actions>
                                    <Button asChild variant="outline">
                                        <Link href={field.link} aria-label={t('Change :name', { name })}>
                                            {t('Change')}
                                        </Link>
                                    </Button>
                                    {fields.length > 1 && <TakeAway field={field} name={name} />}
                                </Actions>,
                            ],
                        };
                    })}
                onReorder={setOrder}
            />
            {fields.length === 1 && (
                <p className="text-sm text-muted-foreground">
                    {t('An item type keeps at least one field. To delete or remove this one, add another first.')}
                </p>
            )}
        </div>
    );
}

Index.layout = (page: ReactElement) => <SpaceLayout>{page}</SpaceLayout>;

function AddField({ create, addShared }: Pick<Props['links'], 'create' | 'addShared'>) {
    const t = useTranslate();

    return (
        <DropdownMenu>
            <DropdownMenuTrigger asChild>
                <Button>
                    <PlusIcon aria-hidden="true" />
                    {t('Add a field')}
                    <ChevronDownIcon aria-hidden="true" />
                </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end">
                <DropdownMenuItem asChild>
                    <Link href={create}>{t('New field')}</Link>
                </DropdownMenuItem>
                <DropdownMenuItem asChild>
                    <Link href={addShared}>{t('Shared field')}</Link>
                </DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    );
}

/** The button that deletes a field of the type, or removes a shared one, which the other types keep. */
function TakeAway({ field: { shared, link }, name }: { field: TypeField; name: string }) {
    const t = useTranslate();

    return shared ? (
        <ConfirmDialog
            button={t('Remove')}
            label={t('Remove :name', { name })}
            title={t('Remove :name from this item type?', { name })}
            description={t('The items of this type lose this field. It stays shared, so you can add it again.')}
            action={link}
            method="delete"
            variant="destructive"
        />
    ) : (
        <DeleteDialog
            name={name}
            description={t('The items of this type lose this field. This cannot be undone.')}
            action={link}
        />
    );
}
