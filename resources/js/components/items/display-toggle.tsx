import { LayoutGridIcon, ListIcon, type LucideIcon } from 'lucide-react';

import { SegmentedControl, SegmentedControlItem } from '@/components/ui/segmented-control';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { type TranslationKey, useTranslation } from '@/lib/i18n';
import { cn } from '@/lib/utils';
import type { ListDisplay } from '@/types';

const displays: { value: ListDisplay; label: TranslationKey; icon: LucideIcon }[] = [
    { value: 'list', label: 'display.list', icon: ListIcon },
    { value: 'grid', label: 'display.grid', icon: LayoutGridIcon },
];

/** Two joined icons: the items as cards, or as a grid of images. `small` for the row of a phone. */
export function DisplayToggle({
    display,
    onChange,
    small,
    className,
}: {
    display: ListDisplay;
    onChange: (display: ListDisplay) => void;
    small?: boolean;
    className?: string;
}) {
    const t = useTranslation();

    return (
        <SegmentedControl<ListDisplay>
            aria-label={t('display.label')}
            value={display}
            onValueChange={(chosen) => chosen && onChange(chosen)}
            className={cn('shrink-0', className)}
        >
            {displays.map(({ value, label, icon: Icon }) => (
                <Tooltip key={value}>
                    <TooltipTrigger
                        render={
                            <SegmentedControlItem
                                value={value}
                                aria-label={t(label)}
                                className={small ? 'h-7.5 px-2.5' : 'h-8.5'}
                            />
                        }
                    >
                        <Icon aria-hidden />
                    </TooltipTrigger>
                    <TooltipContent side="bottom">{t(label)}</TooltipContent>
                </Tooltip>
            ))}
        </SegmentedControl>
    );
}
