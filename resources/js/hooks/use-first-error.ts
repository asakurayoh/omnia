import { type RefObject, useEffect, useState } from 'react';

/** The box at the top of a form, a field in red, or a message, whichever comes first. */
const wrong = '[data-slot="alert"][role="alert"], [data-slot="field"][data-invalid="true"], [data-slot="field-error"]';

/**
 * Brings the first error of a form into view after a refused save, when it's out of it. Call the result once the form
 * has its errors.
 */
export function useFirstError(form: RefObject<HTMLElement | null>): () => void {
    const [refusals, setRefusals] = useState(0);

    useEffect(() => {
        if (refusals > 0) form.current?.querySelector(wrong)?.scrollIntoView({ block: 'nearest' });
    }, [refusals, form]);

    return () => setRefusals((count) => count + 1);
}
