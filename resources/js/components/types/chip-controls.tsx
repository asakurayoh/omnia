import { SlidersHorizontalIcon, XIcon } from 'lucide-react';
import { type KeyboardEvent, type KeyboardEventHandler, type ReactNode, useState } from 'react';

import {
    Popover,
    PopoverContent,
    PopoverDescription,
    PopoverHeader,
    PopoverTitle,
    PopoverTrigger,
} from '@/components/ui/popover';
import { useTranslation } from '@/lib/i18n';
import { cn } from '@/lib/utils';

const chipButton =
    'text-muted-foreground hover:text-foreground focus-visible:ring-ring/50 shrink-0 rounded-sm p-1.5 outline-none focus-visible:ring-[3px]';

/** The × of a property, in a zone of the header or among the fields of an entity. */
export function RemoveButton({ name, onClick }: { name: string; onClick: () => void }) {
    const t = useTranslation();

    return (
        <button type="button" aria-label={t('header.remove', { name })} onClick={onClick} className={chipButton}>
            <XIcon className="size-3.5" />
        </button>
    );
}

/** The sliders button of a property's chip, and the settings it opens under the chip. */
export function ChipSettings({
    label,
    title,
    description,
    chip,
    invalid,
    wide,
    children,
}: {
    /** What the button is for, as it has no text. */
    label: string;
    title: string;
    description: string;
    /** The chip the settings open under. */
    chip: Element | null;
    invalid: boolean;
    /** For the fields of an entity, whose rows need more room. */
    wide: boolean;
    /** The settings; their text fields take `closeOnEnter`. */
    children: (closeOnEnter: KeyboardEventHandler) => ReactNode;
}) {
    const [open, setOpen] = useState(false);

    // Enter would submit the dialog's form, around the popover in the React tree.
    const closeOnEnter = (event: KeyboardEvent) => {
        if (event.key !== 'Enter') return;
        event.preventDefault();
        setOpen(false);
    };

    return (
        <Popover open={open} onOpenChange={setOpen}>
            <PopoverTrigger aria-label={label} aria-invalid={invalid} className={chipButton}>
                <SlidersHorizontalIcon className="size-3.5" />
            </PopoverTrigger>
            <PopoverContent
                anchor={chip}
                align="start"
                className={cn(
                    'max-h-(--available-height) max-w-[calc(100vw-1rem)] gap-4 overflow-y-auto p-4',
                    wide ? 'w-88' : 'w-80',
                )}
            >
                <PopoverHeader>
                    <PopoverTitle>{title}</PopoverTitle>
                    <PopoverDescription className="text-xs">{description}</PopoverDescription>
                </PopoverHeader>
                {children(closeOnEnter)}
            </PopoverContent>
        </Popover>
    );
}

/** What the settings give with example values. `className` is the look of the place that shows it. */
export function SettingsExample({ className, children }: { className?: string; children: ReactNode }) {
    const t = useTranslation();

    return (
        <p className="text-muted-foreground text-xs">
            {t('header.example')} <span className={cn('text-sm whitespace-pre-wrap', className)}>{children}</span>
        </p>
    );
}
