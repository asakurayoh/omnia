import { Link } from '@inertiajs/react';
import { SearchXIcon } from 'lucide-react';

import { EmptyState } from '@/components/empty-state';
import { FilterChip } from '@/components/filters/filter-chip';
import { Button } from '@/components/ui/button';
import { useTranslation } from '@/lib/i18n';
import { capitalize } from '@/lib/text';
import type { TypeName } from '@/types';

/** The entity that the collection is limited to, like “Author: Frank Herbert”, with a cross to show it whole again. */
export function EntityFilter({ type, name }: { type: TypeName; name: string }) {
    const t = useTranslation();

    return (
        <div className="flex">
            <FilterChip
                label={t('filters.chip', { name: capitalize(type.singular.trim()), value: name })}
                render={<Link href="/" />}
            />
        </div>
    );
}

/** What shows when none of the user's items uses the entity, like once the last one is deleted. */
export function NoItemOfEntity({ name }: { name: string }) {
    const t = useTranslation();

    return (
        <EmptyState
            icon={SearchXIcon}
            title={t('collection.no_match_title')}
            description={t('collection.no_match_description', { name })}
        >
            <Button variant="outline" render={<Link href="/" />}>
                {t('collection.show_all')}
            </Button>
        </EmptyState>
    );
}
