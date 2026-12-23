import { secondaryText } from '@/components/header-text';
import { Field, FieldTitle } from '@/components/ui/field';
import { SegmentedControl, SegmentedControlItem } from '@/components/ui/segmented-control';
import { useTranslation } from '@/lib/i18n';
import { cn } from '@/lib/utils';

type Display = 'normal' | 'secondary';

/** How a value of a header looks: normal, or secondary, smaller and paler. */
export function DisplayField({
    id,
    secondary,
    onChange,
}: {
    id: string;
    secondary: boolean;
    onChange: (secondary: boolean) => void;
}) {
    const t = useTranslation();

    return (
        <Field>
            <FieldTitle id={id}>{t('header.display')}</FieldTitle>
            <div>
                <SegmentedControl<Display>
                    value={secondary ? 'secondary' : 'normal'}
                    onValueChange={(display) => display && onChange(display === 'secondary')}
                    aria-labelledby={id}
                >
                    <SegmentedControlItem value="normal">{t('header.normal')}</SegmentedControlItem>
                    <SegmentedControlItem value="secondary">
                        <span className={cn(secondaryText, 'text-inherit')}>{t('header.secondary')}</span>
                    </SegmentedControlItem>
                </SegmentedControl>
            </div>
        </Field>
    );
}
