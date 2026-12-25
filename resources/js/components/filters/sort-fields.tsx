import { useId } from 'react';

import { ButtonGroup } from '@/components/ui/button-group';
import { Field, FieldLabel } from '@/components/ui/field';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useTranslation } from '@/lib/i18n';
import { directionsOf, everyOrder, orderBy, orderKey, sortName } from '@/lib/sort-order';
import type { ListSort, SortDirection, SortOrder } from '@/types';

type Props = {
    /** The order that shows, and the choices of the list. */
    sort: ListSort;
    onChange: (order: SortOrder) => void;
};

type Choice<T extends string> = { value: T; label: string };

/** What sorts a list, then its direction, joined into one control for the column of a list. */
export function SortFields({ sort, onChange }: Props) {
    const t = useTranslation();
    const id = useId();
    const chosen = sort.choices.find(({ by }) => by === sort.by);
    const choices = sort.choices.map((choice) => ({ value: choice.by, label: sortName(choice, t) }));
    const directions: Choice<SortDirection>[] = chosen ? directionsOf(chosen, t) : [];

    return (
        <Field>
            <FieldLabel id={id}>{t('sort.by')}</FieldLabel>
            <ButtonGroup className="w-full">
                <Select<string>
                    value={sort.by}
                    items={choices}
                    onValueChange={(by) => {
                        const order = by && by !== sort.by && orderBy(sort.choices, by);
                        if (order) onChange(order);
                    }}
                >
                    <SelectTrigger aria-labelledby={id} className="min-w-0 flex-2">
                        <SelectValue className="block truncate" />
                    </SelectTrigger>
                    <Choices choices={choices} />
                </Select>
                <Select<SortDirection>
                    value={sort.direction}
                    items={directions}
                    onValueChange={(direction) => direction && onChange({ by: sort.by, direction })}
                >
                    <SelectTrigger
                        aria-label={t('sort.direction')}
                        className="min-w-0 flex-1 gap-0.5 px-2 [&_svg]:size-3.5"
                    >
                        <SelectValue className="block truncate" />
                    </SelectTrigger>
                    <Choices choices={directions} />
                </Select>
            </ButtonGroup>
        </Field>
    );
}

/** The same in one small select, beside the button of the filters. It shrinks, with an ellipsis, to stay on its row. */
export function SortSelect({ sort, onChange }: Props) {
    const t = useTranslation();
    const orders = everyOrder(sort, t);

    return (
        <Select<string>
            value={orderKey(sort)}
            items={orders}
            onValueChange={(chosen) => {
                const order = orders.find(({ value }) => value === chosen)?.order;
                if (order) onChange(order);
            }}
        >
            <SelectTrigger aria-label={t('sort.by')} size="sm" className="min-w-0 *:data-[slot=select-value]:block">
                <SelectValue className="block truncate" />
            </SelectTrigger>
            <Choices choices={orders} />
        </Select>
    );
}

/** The list of a select, as wide as its longest choice, which wraps when it is very long. */
export function Choices<T extends string>({ choices }: { choices: Choice<T>[] }) {
    return (
        <SelectContent align="start" alignItemWithTrigger={false} className="w-auto max-w-80 min-w-(--anchor-width)">
            {choices.map(({ value, label }) => (
                <SelectItem key={value} value={value}>
                    <span className="wrap-anywhere whitespace-normal">{label}</span>
                </SelectItem>
            ))}
        </SelectContent>
    );
}
