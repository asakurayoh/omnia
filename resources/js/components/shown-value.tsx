import { Gallery } from '@/components/gallery';
import { HeaderText } from '@/components/header-text';
import { UncopiedHyphens } from '@/components/uncopied-hyphens';
import { WebLink } from '@/components/web-link';
import { isShownGallery } from '@/lib/galleries';
import { useTranslation } from '@/lib/i18n';
import type { CardValues } from '@/lib/item-header';
import { shownValue } from '@/lib/item-values';
import { isWebAddress, openableUrl } from '@/lib/web-address';

/**
 * A value on a card, or the entities or the images of a property; `large` on the page of an item or an entity. The
 * images open larger over `label`, the name of the property, and `name`, the title of the item or the entity. A web
 * address that a link can't open safely is plain text.
 */
export function ShownValue({
    value,
    label,
    name,
    large,
}: {
    value: CardValues[string];
    label?: string;
    name?: string;
    large?: boolean;
}) {
    const t = useTranslation();

    if (isShownGallery(value)) return <Gallery images={value.images} label={label} name={name} large={large} />;
    if (Array.isArray(value)) return <HeaderText segments={value} />;

    const url = isWebAddress(value) ? openableUrl(value.url) : null;
    if (isWebAddress(value) && url) return <WebLink url={url} text={value.text} />;

    return <UncopiedHyphens text={shownValue(value, t)} />;
}
