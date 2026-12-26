import { Link, usePage } from '@inertiajs/react';
import { PlusIcon, ShapesIcon } from 'lucide-react';

import { EmptyState } from '@/components/empty-state';
import { Button } from '@/components/ui/button';
import { useTranslation } from '@/lib/i18n';
import type { SharedProps } from '@/types';

/** What a page about the user's items says without any item type, to those who can create one and to the others. */
export function NoItemTypes() {
    const t = useTranslation();
    const { auth } = usePage<SharedProps>().props;
    const canManageItemTypes = auth.user?.permissions.includes('manage item types') ?? false;

    return (
        <EmptyState
            icon={ShapesIcon}
            title={t('item_types.empty_title')}
            description={t(canManageItemTypes ? 'collection.no_item_types_create' : 'collection.no_item_types_ask')}
        >
            {canManageItemTypes && (
                <Button render={<Link href="/item-types" />}>
                    <PlusIcon />
                    {t('item_types.create_first')}
                </Button>
            )}
        </EmptyState>
    );
}
