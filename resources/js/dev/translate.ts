import { type Text, translate } from '@/i18n';

/** The toolbar is outside the pages, so it reads their language on the document. */
export function useDocumentTranslate() {
    const locale = document.documentElement.lang === 'fr' ? 'fr' : 'en';

    return (text: Text, values?: Record<string, string | number>) => translate(locale, text, values);
}
