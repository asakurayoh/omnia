import { type Choice, Choices } from '@/components/filters/filter-select';
import { Select, SelectContent, SelectTrigger, SelectValue } from '@/components/ui/select';

type Props = {
    /** Its name for screen readers: nothing else on the page names it. */
    label: string;
    value: string | undefined;
    choices: Choice[];
    onChange: (value: string) => void;
    className?: string;
};

/** A select that changes what the page shows, without a label beside it. */
export function ChoiceSelect({ label, value, choices, onChange, className }: Props) {
    return (
        <Select<string> value={value} items={choices} onValueChange={(chosen) => chosen && onChange(chosen)}>
            <SelectTrigger aria-label={label} className={className}>
                <SelectValue />
            </SelectTrigger>
            <SelectContent>
                <Choices choices={choices} />
            </SelectContent>
        </Select>
    );
}
