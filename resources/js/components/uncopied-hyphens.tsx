import { Fragment } from 'react';

import { uncopiedHyphen } from '@/lib/property-rules';

/**
 * A text whose stand-ins for the hyphens of an ISBN are generated content, so that copying it takes its digits only,
 * while a screen reader still reads the whole number.
 */
export function UncopiedHyphens({ text }: { text: string }) {
    return text.split(uncopiedHyphen).map((part, index) => (
        <Fragment key={index}>
            {index > 0 && <span data-hyphen="-" className="before:content-[attr(data-hyphen)]" />}
            {part}
        </Fragment>
    ));
}
