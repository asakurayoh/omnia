import { Choice } from '@/components/choice';
import type { Locale } from '@/i18n';

interface Props {
    label: string;
    selected?: Locale;
    error?: string;
}

/** The field `language` of a form. Each language is written in its own words. */
export function LanguageChoice(props: Props) {
    return (
        <Choice
            name="language"
            options={[
                { value: 'fr', label: 'Français', lang: 'fr' },
                { value: 'en', label: 'English', lang: 'en' },
            ]}
            {...props}
        />
    );
}
