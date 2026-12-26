import { useSyncExternalStore } from 'react';

import { useTranslation } from '@/lib/i18n';
import { rememberedList, wayBack } from '@/lib/way-back';
import type { ItemType } from '@/types';

/** The list that the page of an item, at `path`, goes back to: the one it was opened from, or that of its type. */
export function useWayBack(path: string, itemType: ItemType): { href: string; label: string } {
    const t = useTranslation();
    const address = useSyncExternalStore(
        () => () => {},
        () => rememberedList(path),
        () => '',
    );
    const ofType = { href: `/collection/${itemType.slug}`, label: itemType.plural };

    return wayBack([{ href: '/', label: t('nav.all_items') }, ofType], address);
}
