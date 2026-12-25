import { usePage } from '@inertiajs/react';

import type { Formats } from '@/lib/formats';
import type { SharedProps } from '@/types';

/** How the application shows values; visitors have no table of ISBNs, and see none of them. */
export function useFormats(): Formats {
    const { isbnRanges, locale } = usePage<SharedProps>().props;

    return { ranges: isbnRanges ?? {}, locale };
}
