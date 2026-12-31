import { useId } from 'react';

import type { Locale } from '@/i18n';

const languages = { fr: 'Français', en: 'English' } as const;

interface Props {
    label: string;
    selected?: Locale;
    error?: string;
}

/** The field `language` of a form. Each language is written in its own words. */
export function LanguageChoice({ label, selected, error }: Props) {
    const errorId = useId();

    return (
        <fieldset
            role="radiogroup"
            aria-invalid={error ? true : undefined}
            aria-describedby={error ? errorId : undefined}
        >
            <legend className="text-sm font-semibold">{label}</legend>
            <div className="flex gap-6">
                {(['fr', 'en'] as const).map((language) => (
                    <label
                        key={language}
                        lang={language}
                        className="flex min-h-11 cursor-pointer items-center gap-2 lg:min-h-9"
                    >
                        <input
                            type="radio"
                            name="language"
                            value={language}
                            defaultChecked={language === selected}
                            className="size-4 accent-primary"
                        />
                        {languages[language]}
                    </label>
                ))}
            </div>
            {error && (
                <p id={errorId} className="text-sm text-destructive">
                    {error}
                </p>
            )}
        </fieldset>
    );
}
