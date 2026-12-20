import { SegmentedControl, SegmentedControlItem } from '@/components/ui/segmented-control';
import { type Locale, locales } from '@/lib/i18n';

type LanguageToggleProps = {
    value: Locale;
    onValueChange: (locale: Locale) => void;
    disabled?: boolean;
    /** The id of the label naming the control. */
    'aria-labelledby'?: string;
    /** Names the control when no label does. */
    'aria-label'?: string;
};

/** English | Français, side by side. One language is always selected. */
export function LanguageToggle({ value, onValueChange, ...props }: LanguageToggleProps) {
    return (
        <SegmentedControl<Locale>
            value={value}
            // Only a reset to an empty default or a controller could pass null, and neither is used here.
            onValueChange={(locale) => onValueChange(locale as Locale)}
            {...props}
        >
            {(Object.keys(locales) as Locale[]).map((locale) => (
                <SegmentedControlItem key={locale} value={locale} lang={locale} className="flex-1">
                    {locales[locale]}
                </SegmentedControlItem>
            ))}
        </SegmentedControl>
    );
}
