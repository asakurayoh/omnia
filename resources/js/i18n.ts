import { usePage } from '@inertiajs/react';

import french from '../../lang/fr.json';

export type Locale = 'en' | 'fr';

type Translations = typeof french;

/** An English text that `lang/fr.json` translates. The plurals, which have several forms, are for the server only. */
export type Text = { [Key in keyof Translations]: Translations[Key] extends string ? Key : never }[keyof Translations];

type Values = Record<string, string | number>;

export function translate(locale: Locale, text: Text, values: Values = {}): string {
    const translated = locale === 'fr' ? french[text] : text;

    return translated.replace(/:(\w+)/g, (placeholder, name: string) => String(values[name] ?? placeholder));
}

export function useTranslate() {
    // An error page can come without the shared props.
    const { locale = 'en' } = usePage<{ locale?: Locale }>().props;

    return (text: Text, values?: Values) => translate(locale, text, values);
}
