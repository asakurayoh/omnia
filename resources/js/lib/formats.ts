import { showDate } from '@/lib/dates';
import type { Locale } from '@/lib/i18n';
import type { IsbnRanges } from '@/lib/isbn';
import { showText } from '@/lib/property-rules';
import type { Property } from '@/types';

/** What the way the application shows a value depends on, besides its property: `Formats` on the server. */
export type Formats = {
    /** Where the hyphens of an ISBN go. */
    ranges: IsbnRanges;
    /** The language of the dates. */
    locale: Locale;
};

/** The text of a value as it's shown: a date in words, and any other in its format, whose hyphens are `hyphen`. */
export function formatValue(
    { kind, rules }: Pick<Property, 'kind' | 'rules'>,
    text: string,
    { ranges, locale }: Formats,
    hyphen?: string,
): string {
    return kind === 'date' ? showDate(text, locale) : showText(rules?.format, text, ranges, hyphen);
}
