import { ChevronDownIcon } from 'lucide-react';

import { Button } from '@/components/ui/button';
import { ButtonGroup, ButtonGroupSeparator } from '@/components/ui/button-group';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { useMediaQuery } from '@/hooks/use-media-query';
import { useTranslation } from '@/lib/i18n';
import type { TypeName } from '@/types';

/** What the form opens on again once it added one: nothing filled in, or a copy of it. */
export type AddingNext = 'empty' | 'copy';

/**
 * The split button of the form of a new item or entity: the button itself submits the form, and the menu joined to it
 * has the other ways to add.
 */
export function AddButton({
    type,
    withImage,
    disabled,
    onAddNext,
    className,
    onAnimationEnd,
}: {
    type: Pick<TypeName, 'gender'>;
    /** Whether what it adds can have an image. */
    withImage: boolean;
    disabled: boolean;
    onAddNext: (next: AddingNext) => void;
    className?: string;
    onAnimationEnd?: () => void;
}) {
    const t = useTranslation();
    // On a phone, the arrow is at the right of the dialog: the menu opens toward the left, to stay within it.
    const isStacked = useMediaQuery('(width < 40rem)');
    const ways = [
        { next: 'empty', label: `items.add_another_${type.gender}`, hint: 'items.add_another_hint' },
        {
            next: 'copy',
            label: 'items.add_copy',
            hint: withImage ? 'items.add_copy_hint_image' : 'items.add_copy_hint',
        },
    ] as const;

    return (
        <ButtonGroup
            className={className}
            // The end of the menu's own animation bubbles up here too.
            onAnimationEnd={({ target, currentTarget }) => target === currentTarget && onAnimationEnd?.()}
        >
            <Button type="submit" disabled={disabled} className="flex-1">
                {t('common.add')}
            </Button>
            <ButtonGroupSeparator className="bg-primary/75" />
            <DropdownMenu>
                <DropdownMenuTrigger
                    disabled={disabled}
                    render={<Button type="button" size="icon" aria-label={t('items.add_other_ways')} />}
                >
                    <ChevronDownIcon />
                </DropdownMenuTrigger>
                <DropdownMenuContent
                    side="top"
                    align={isStacked ? 'end' : 'start'}
                    className="max-w-[calc(100vw-3.5rem)]"
                >
                    {ways.map(({ next, label, hint }) => (
                        <DropdownMenuItem
                            key={next}
                            disabled={disabled}
                            onSelect={() => onAddNext(next)}
                            className="flex-col items-start gap-0.5"
                        >
                            {t(label)}
                            <span className="text-muted-foreground text-xs">{t(hint)}</span>
                        </DropdownMenuItem>
                    ))}
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    );
}
