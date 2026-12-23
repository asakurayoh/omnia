import { HeaderText } from '@/components/header-text';
import { UncopiedHyphens } from '@/components/uncopied-hyphens';
import { useTranslation } from '@/lib/i18n';
import type { CardValues } from '@/lib/item-header';
import { shownValue } from '@/lib/item-values';

/** A value on a card, or the entities of a property. */
export function ShownValue({ value }: { value: CardValues[string] }) {
    const t = useTranslation();

    return Array.isArray(value) ? <HeaderText segments={value} /> : <UncopiedHyphens text={shownValue(value, t)} />;
}
