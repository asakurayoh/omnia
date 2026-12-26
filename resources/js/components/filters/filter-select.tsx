import { useId } from 'react';

import { Field, FieldLabel } from '@/components/ui/field';
import {
    Select,
    SelectContent,
    SelectGroup,
    SelectItem,
    SelectLabel,
    SelectTrigger,
    SelectValue,
} from '@/components/ui/select';

export type Choice = { value: string; label: string };

type Props = {
    label: string;
    /** The first choice, which filters nothing, like “All types”. */
    allLabel: string;
    /** Empty without a filter. */
    value: string;
    choices?: Choice[];
    /** Choices under a title, after `choices`; one without any doesn't show. */
    groups?: { label: string; choices: Choice[] }[];
    onChange: (value: string) => void;
};

const ALL = 'all';

/** A filter with a few choices to pick from, and one that clears it. */
export function FilterSelect({ label, allLabel, value, choices = [], groups = [], onChange }: Props) {
    const id = useId();
    const first = [{ value: ALL, label: allLabel }, ...choices];

    return (
        <Field>
            <FieldLabel id={id} className="wrap-anywhere">
                {label}
            </FieldLabel>
            <Select<string>
                value={value || ALL}
                items={[...first, ...groups.flatMap(({ choices }) => choices)]}
                onValueChange={(chosen) => onChange(chosen && chosen !== ALL ? chosen : '')}
            >
                <SelectTrigger aria-labelledby={id} className="w-full">
                    <SelectValue />
                </SelectTrigger>
                <SelectContent>
                    <SelectGroup>
                        <Choices choices={first} />
                    </SelectGroup>
                    {groups
                        .filter(({ choices }) => choices.length > 0)
                        .map(({ label, choices }) => (
                            <SelectGroup key={label}>
                                <SelectLabel>{label}</SelectLabel>
                                <Choices choices={choices} />
                            </SelectGroup>
                        ))}
                </SelectContent>
            </Select>
        </Field>
    );
}

/** The options of a select. With `wrap`, a very long one goes on several lines. */
export function Choices({ choices, wrap = false }: { choices: Choice[]; wrap?: boolean }) {
    return choices.map(({ value, label }) => (
        <SelectItem key={value} value={value}>
            {wrap ? <span className="wrap-anywhere whitespace-normal">{label}</span> : label}
        </SelectItem>
    ));
}
