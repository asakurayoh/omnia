import { usePage } from '@inertiajs/react';

import type { IsbnRanges } from '@/lib/isbn';
import type { SharedProps } from '@/types';

const none: IsbnRanges = {};

/** Where the hyphens of an ISBN go; visitors have no table, and see none of them. */
export function useIsbnRanges(): IsbnRanges {
    return usePage<SharedProps>().props.isbnRanges ?? none;
}
