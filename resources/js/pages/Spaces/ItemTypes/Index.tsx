import { Form, Link } from '@inertiajs/react';
import { PlusIcon } from 'lucide-react';
import { type ReactElement, useState } from 'react';

import { DialogButtons } from '@/components/dialog-buttons';
import { PageHeader } from '@/components/page-header';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogTrigger } from '@/components/ui/dialog';
import { SortableTable } from '@/components/ui/sortable-table';
import { Actions } from '@/components/ui/table';
import { useSavedOrder } from '@/hooks/use-saved-order';
import { useTranslate } from '@/i18n';
import { SpaceLayout } from '@/layouts/space-layout';
import { focusContent } from '@/lib/focus';
import { iconNamed } from '@/lib/icons';

interface ItemType {
    id: string;
    name: string;
    address: string;
    icon: string;
    /** How many fields it has. */
    fields: number;
    link: string;
}

interface Props {
    types: ItemType[];
    links: { create: string; order: string };
}

export default function Index({ types, links }: Props) {
    const t = useTranslate();
    const [order, setOrder] = useSavedOrder(
        types.map(({ id }) => id),
        links.order,
        'types',
    );

    const create = (
        <Button asChild>
            <Link href={links.create}>
                <PlusIcon aria-hidden="true" />
                {t('Create an item type')}
            </Link>
        </Button>
    );

    if (types.length === 0) {
        return (
            <div className="flex flex-col items-start gap-4">
                <PageHeader title={t('Item types')} />
                <p className="max-w-prose text-muted-foreground">
                    {t(
                        'An item type describes something that the space collects, like books, records or figurines. Each type will have its own fields to fill in.',
                    )}
                </p>
                {create}
            </div>
        );
    }

    return (
        <div className="flex flex-col gap-6">
            <PageHeader title={t('Item types')} count={types.length} action={create} />
            <SortableTable
                label={t('Item types')}
                columns={[t('Name'), t('Address'), t('Fields'), t('Actions')]}
                rows={types
                    .toSorted((a, b) => order.indexOf(a.id) - order.indexOf(b.id))
                    .map((itemType) => ({
                        key: itemType.id,
                        name: itemType.name,
                        cells: [
                            <Name itemType={itemType} />,
                            itemType.address,
                            itemType.fields,
                            <Actions>
                                <Button asChild variant="outline">
                                    <Link href={itemType.link} aria-label={t('Change :name', { name: itemType.name })}>
                                        {t('Change')}
                                    </Link>
                                </Button>
                                <Delete itemType={itemType} />
                            </Actions>,
                        ],
                    }))}
                onReorder={setOrder}
            />
        </div>
    );
}

Index.layout = (page: ReactElement) => <SpaceLayout>{page}</SpaceLayout>;

function Name({ itemType: { name, icon } }: { itemType: ItemType }) {
    const Icon = iconNamed(icon);

    return (
        <span className="flex items-center gap-2.5 font-semibold max-lg:text-right">
            <Icon aria-hidden="true" className="size-5 shrink-0" />
            <span className="min-w-0">{name}</span>
        </span>
    );
}

function Delete({ itemType: { name, link } }: { itemType: ItemType }) {
    const t = useTranslate();
    const [open, setOpen] = useState(false);

    return (
        <Dialog open={open} onOpenChange={setOpen}>
            <DialogTrigger asChild>
                <Button variant="outline" aria-label={t('Delete :name', { name })}>
                    {t('Delete')}
                </Button>
            </DialogTrigger>
            <DialogContent
                title={t('Delete :name?', { name })}
                description={t('The fields of this item type are deleted with it. This cannot be undone.')}
            >
                <Form
                    action={link}
                    method="delete"
                    onSuccess={() => {
                        setOpen(false);
                        focusContent();
                    }}
                >
                    {({ processing }) => (
                        <DialogButtons>
                            <Button type="submit" variant="destructive" disabled={processing}>
                                {t('Delete')}
                            </Button>
                        </DialogButtons>
                    )}
                </Form>
            </DialogContent>
        </Dialog>
    );
}
