import { Fragment } from 'react';

import { useTranslation } from '@/lib/i18n';
import type { Values } from '@/lib/item-header';
import { shownValue } from '@/lib/item-values';
import { uncopiedHyphen } from '@/lib/property-rules';

/**
 * A value on a card. The hyphens of an ISBN are generated content, so that copying it takes its digits only, while a
 * screen reader still reads the whole number.
 */
export function ShownValue({ value }: { value: Values[string] }) {
    const t = useTranslation();

    return shownValue(value, t)
        .split(uncopiedHyphen)
        .map((part, index) => (
            <Fragment key={index}>
                {index > 0 && <span data-hyphen="-" className="before:content-[attr(data-hyphen)]" />}
                {part}
            </Fragment>
        ));
}
