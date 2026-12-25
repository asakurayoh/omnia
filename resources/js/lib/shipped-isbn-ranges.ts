import type { Formats } from '@/lib/formats';
import type { IsbnRanges } from '@/lib/isbn';

import shipped from '../../isbn-ranges.json';

/** The table that Omnia ships with, for the tests only: a page gets the one in use from the server. */
export const shippedIsbnRanges = shipped.ranges as unknown as IsbnRanges;

/** The same, in English. */
export const shippedFormats: Formats = { ranges: shippedIsbnRanges, locale: 'en' };
