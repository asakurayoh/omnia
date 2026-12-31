import { Link } from '@inertiajs/react';
import { PlusIcon } from 'lucide-react';
import type { ReactElement } from 'react';

import { DeleteDialog } from '@/components/delete-dialog';
import { PageHeader } from '@/components/page-header';
import { Button } from '@/components/ui/button';
import { SortableTable } from '@/components/ui/sortable-table';
import { Actions } from '@/components/ui/table';
import { useSavedOrder } from '@/hooks/use-saved-order';
import { useTranslate } from '@/i18n';
import { SpaceLayout } from '@/layouts/space-layout';

interface TypeField {
    id: string;
    name: string;
    address: string;
    /** The title of its kind. */
    kind: string;
    settings: { label: string; value: string }[];
    required: boolean;
    link: string;
}

interface Props {
    /** The name of the type. */
    itemType: string;
    fields: TypeField[];
    links: { create: string; order: string };
}

export default function Index({ itemType, fields, links }: Props) {
    const t = useTranslate();
    const [order, setOrder] = useSavedOrder(
        fields.map(({ id }) => id),
        links.order,
        'fields',
    );

    /** What tells a field from the others: its name, with its address when several have the same name. */
    const label = ({ name, address }: TypeField) =>
        fields.filter((field) => field.name === name).length > 1 ? `${name} (${address})` : name;

    return (
        <div className="flex flex-col gap-6">
            <PageHeader
                eyebrow={itemType}
                title={t('Fields')}
                count={fields.length}
                action={
                    <Button asChild>
                        <Link href={links.create}>
                            <PlusIcon aria-hidden="true" />
                            {t('Add a field')}
                        </Link>
                    </Button>
                }
            />
            <SortableTable
                label={t('Fields')}
                columns={[t('Name'), t('Kind'), t('Required'), t('Actions')]}
                rows={fields
                    .toSorted((a, b) => order.indexOf(a.id) - order.indexOf(b.id))
                    .map((field) => ({
                        key: field.id,
                        name: label(field),
                        cells: [
                            <div className="max-lg:text-right">
                                <span className="font-semibold">{field.name}</span>
                                <span className="block text-muted-foreground">{field.address}</span>
                            </div>,
                            <Kind kind={field.kind} settings={field.settings} />,
                            field.required ? t('Yes') : t('No'),
                            <Actions>
                                <Button asChild variant="outline">
                                    <Link href={field.link} aria-label={t('Change :name', { name: label(field) })}>
                                        {t('Change')}
                                    </Link>
                                </Button>
                                {fields.length > 1 && (
                                    <DeleteDialog
                                        name={label(field)}
                                        description={t(
                                            'The items of this type lose this field. This cannot be undone.',
                                        )}
                                        action={field.link}
                                    />
                                )}
                            </Actions>,
                        ],
                    }))}
                onReorder={setOrder}
            />
            {fields.length === 1 && (
                <p className="text-sm text-muted-foreground">
                    {t('An item type keeps at least one field. To delete this one, add another first.')}
                </p>
            )}
        </div>
    );
}

Index.layout = (page: ReactElement) => <SpaceLayout>{page}</SpaceLayout>;

/** The kind of a field, with its settings below. */
function Kind({ kind, settings }: Pick<TypeField, 'kind' | 'settings'>) {
    const t = useTranslate();

    return (
        <div className="max-lg:text-right">
            {kind}
            {settings.length > 0 && (
                <ul className="text-muted-foreground">
                    {settings.map(({ label, value }) => (
                        <li key={label}>{t(':label: :value', { label, value })}</li>
                    ))}
                </ul>
            )}
        </div>
    );
}
