import { FieldBubble } from '@/components/field-help';
import { PopoverTrigger } from '@/components/ui/popover';
import { useTranslation } from '@/lib/i18n';
import { cn } from '@/lib/utils';

/**
 * The `*` of a required field, which says so on hover or tap. `FieldLabel` shows it with `required`; alone, it's for a
 * label that isn't one. The keyboard and screen readers skip it: the control says that it's required, with
 * `aria-required` or `required`.
 */
export function RequiredMark({ className }: { className?: string }) {
    const t = useTranslation();

    return (
        <FieldBubble
            className="w-auto"
            // Tapped, it leaves the focus in the field being filled.
            initialFocus="none"
            trigger={
                <PopoverTrigger
                    aria-hidden
                    tabIndex={-1}
                    onMouseDown={(event) => event.preventDefault()}
                    className={cn(
                        // The area to hover or tap is larger than the mark, without taking more room.
                        'text-muted-foreground relative cursor-default text-sm leading-snug font-medium outline-none select-none after:absolute after:-inset-x-1.5 after:-inset-y-1',
                        className,
                    )}
                >
                    *
                </PopoverTrigger>
            }
        >
            {t('common.required')}
        </FieldBubble>
    );
}
