import { Link } from '@inertiajs/react';

import { useTranslation } from '@/lib/i18n';

/** How many of the user's own items use an entity, as a link to them, or a muted 0. As tall as the row's buttons. */
export function OwnItemCount({ entity, name, count }: { entity: string; name: string; count: number }) {
    const t = useTranslation();

    if (count === 0) {
        return <span className="text-muted-foreground leading-10 md:leading-8 tabular-nums">0</span>;
    }

    return (
        <Link
            href={`/?entity=${entity}`}
            aria-label={t(`entities.items_of_${count === 1 ? 'one' : 'other'}`, { name, count })}
            className="inline-block min-w-6 leading-10 md:leading-8 tabular-nums underline underline-offset-4"
        >
            {count}
        </Link>
    );
}
