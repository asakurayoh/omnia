import { Head, Link, usePage } from '@inertiajs/react';
import { ChevronRightIcon, ShapesIcon } from 'lucide-react';

import { EmptyState } from '@/components/empty-state';
import { countText } from '@/components/items/item-title';
import { TypeInitial } from '@/components/types/type-list';
import { Button } from '@/components/ui/button';
import { Card } from '@/components/ui/card';
import { appLayout } from '@/layouts/page-layouts';
import { useTranslation } from '@/lib/i18n';
import type { EntityType, SharedProps } from '@/types';

type ListedType = Omit<EntityType, 'properties'> & { entities_count: number };

type Props = {
    /** In the administrators' order. */
    entityTypes: ListedType[];
};

export default function EntityLists({ entityTypes }: Props) {
    const t = useTranslation();
    const { auth } = usePage<SharedProps>().props;
    const canManageTypes = auth.user?.permissions.includes('manage entity types') ?? false;

    return (
        <>
            <Head title={t('entities.title')} />
            <div className="flex flex-col gap-1">
                <h1 className="text-2xl font-semibold">{t('entities.title')}</h1>
                <p className="text-muted-foreground">{t('entities.description')}</p>
            </div>
            {entityTypes.length === 0 ? (
                <EmptyState
                    icon={ShapesIcon}
                    title={t('entity_types.empty_title')}
                    description={t(canManageTypes ? 'entities.no_types_create' : 'entities.no_types_ask')}
                >
                    {canManageTypes && (
                        <Button render={<Link href="/entity-types" />}>{t('entity_types.title')}</Button>
                    )}
                </EmptyState>
            ) : (
                <ul className="grid gap-4 sm:grid-cols-2">
                    {entityTypes.map((type) => (
                        <li key={type.id} className="min-w-0">
                            <TypeLink type={type} />
                        </li>
                    ))}
                </ul>
            )}
        </>
    );
}

function TypeLink({ type }: { type: ListedType }) {
    const t = useTranslation();

    return (
        <Link
            href={`/entities/${type.slug}`}
            className="focus-visible:ring-ring/50 block h-full rounded-xl outline-none focus-visible:ring-[3px]"
        >
            <Card className="hover:border-foreground/20 h-full flex-row items-center gap-4 p-5 transition-[border-color,box-shadow] hover:shadow-md">
                <TypeInitial type={type} className="size-11 rounded-xl text-lg" />
                <div className="flex min-w-0 flex-1 flex-col gap-0.5">
                    <h2 className="text-base font-semibold wrap-anywhere">{type.plural}</h2>
                    <p className="text-muted-foreground text-sm wrap-anywhere">
                        {countText(type, type.entities_count, t)}
                    </p>
                </div>
                <ChevronRightIcon aria-hidden className="text-muted-foreground size-5 shrink-0" />
            </Card>
        </Link>
    );
}

EntityLists.layout = appLayout;
