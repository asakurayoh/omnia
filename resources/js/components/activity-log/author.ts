import type { Translate, TranslationKey } from '@/lib/i18n';
import type { ActivityCauser } from '@/types';

/** The authors that are not users. */
export const authors: Record<string, TranslationKey> = {
    console: 'activity.console',
};

/** What an author is called: `name` for a user who still exists, or something in brackets. */
export function authorName(
    { causer_type: type, causer_id: id }: ActivityCauser,
    name: string | null | undefined,
    t: Translate,
): string {
    if (type === 'user' && id) return name ?? t('activity.deleted_user', { id });

    return t(authors[type ?? ''] ?? 'activity.unknown_author');
}
