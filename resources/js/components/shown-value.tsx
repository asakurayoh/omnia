import { HeaderText } from '@/components/header-text';
import { UncopiedHyphens } from '@/components/uncopied-hyphens';
import { WebLink } from '@/components/web-link';
import { useTranslation } from '@/lib/i18n';
import type { CardValues } from '@/lib/item-header';
import { shownValue } from '@/lib/item-values';
import { isWebAddress, openableUrl } from '@/lib/web-address';

/** A value on a card, or the entities of a property. A web address that a link can't open safely is plain text. */
export function ShownValue({ value }: { value: CardValues[string] }) {
    const t = useTranslation();

    if (Array.isArray(value)) return <HeaderText segments={value} />;

    const url = isWebAddress(value) ? openableUrl(value.url) : null;
    if (isWebAddress(value) && url) return <WebLink url={url} text={value.text} />;

    return <UncopiedHyphens text={shownValue(value, t)} />;
}
