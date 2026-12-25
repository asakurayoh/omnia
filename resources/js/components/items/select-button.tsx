import { CheckIcon, PlusIcon } from 'lucide-react';

import { Button } from '@/components/ui/button';
import { useTranslation } from '@/lib/i18n';

/** Whether an item is selected, and what changes it. */
export type Selecting = { selected: boolean; onToggle: () => void };

/** The button of a card or of a tile that selects its item, whose title tells it from the others. */
export function SelectButton({
    selected,
    onToggle,
    name,
    className,
}: Selecting & {
    name: string;
    className?: string;
}) {
    const t = useTranslation();

    return (
        <Button
            variant={selected ? 'default' : 'outline'}
            size="sm"
            className={className}
            aria-pressed={selected}
            onClick={onToggle}
        >
            {selected ? <CheckIcon /> : <PlusIcon />}
            {t(selected ? 'selection.selected' : 'selection.select')}
            <span className="sr-only">{name}</span>
        </Button>
    );
}
