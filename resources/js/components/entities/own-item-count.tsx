import { EntityLink } from '@/components/entities/entity-link';
import { useTranslation } from '@/lib/i18n';

/**
 * How many of the user's own items use an entity, as a link to them at `href`, or a muted “None”. As tall as the row's
 * buttons.
 */
export function OwnItemCount({ href, name, count }: { href: string; name: string; count: number }) {
    const t = useTranslation();

    if (count === 0) {
        return <span className="text-muted-foreground leading-10 md:leading-8">{t('entities.no_items')}</span>;
    }

    return (
        <EntityLink
            solid
            href={href}
            aria-label={t(`entities.items_of_${count === 1 ? 'one' : 'other'}`, { name, count })}
            className="inline-block min-w-6 leading-10 tabular-nums md:leading-8"
        >
            {count}
        </EntityLink>
    );
}
