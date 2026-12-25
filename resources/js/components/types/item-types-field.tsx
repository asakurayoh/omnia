import { useState } from 'react';

import { useTypeFamily } from '@/components/types/type-family';
import {
    Combobox,
    ComboboxChipList,
    ComboboxContent,
    ComboboxControl,
    ComboboxEmpty,
    ComboboxInput,
    ComboboxItem,
    ComboboxList,
    ComboboxTrigger,
} from '@/components/ui/combobox';
import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { useTranslation } from '@/lib/i18n';
import type { LinkedItemTypes } from '@/types';

const all = 'all';

/** What is chosen once `value` was: every type and some of them replace each other. */
export function chosenTypes(value: string[], before: LinkedItemTypes): LinkedItemTypes {
    if (!value.includes(all)) return value;
    const others = value.filter((id) => id !== all);

    return before === all && others.length > 0 ? others : all;
}

/** The types of the items that a property can link to, as chips: some of them, or all, those added later included. */
export function ItemTypesField({
    id,
    value,
    onChange,
    error,
}: {
    id: string;
    value: LinkedItemTypes;
    onChange: (value: LinkedItemTypes) => void;
    error: string | undefined;
}) {
    const t = useTranslation();
    const { sharing } = useTypeFamily();
    /** The list opens against the box rather than its input alone. */
    const [box, setBox] = useState<HTMLDivElement | null>(null);
    const choices = [
        { value: all, label: t('properties.all_item_types') },
        ...(sharing?.itemTypes ?? []).map((type) => ({ value: type.id, label: type.plural })),
    ];
    const chosen = value === all ? [all] : value;

    return (
        <Field data-invalid={!!error}>
            <FieldLabel htmlFor={id} required>
                {t('properties.linked_item_types')}
            </FieldLabel>
            <Combobox<string, true>
                multiple
                value={chosen}
                onValueChange={(changed) => onChange(chosenTypes(changed, value))}
                items={choices}
                itemToLabel={(type) => choices.find((choice) => choice.value === type)?.label ?? ''}
                autoHighlight
            >
                <ComboboxControl ref={setBox}>
                    <ComboboxChipList removeLabel={(name) => t('properties.linked_item_types_remove', { name })}>
                        <ComboboxInput
                            id={id}
                            aria-required
                            aria-invalid={!!error}
                            placeholder={
                                chosen.length === 0 ? t('properties.linked_item_types_placeholder') : undefined
                            }
                        />
                    </ComboboxChipList>
                    <ComboboxTrigger aria-label={t('entities.show_list')} />
                </ComboboxControl>
                <ComboboxContent anchor={box}>
                    <ComboboxEmpty>{({ empty }) => (empty ? t('entities.no_match') : null)}</ComboboxEmpty>
                    <ComboboxList>
                        {choices.map((choice) => (
                            <ComboboxItem key={choice.value} value={choice.value} label={choice.label}>
                                {choice.label}
                            </ComboboxItem>
                        ))}
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
            <FieldError>{t.message(error)}</FieldError>
        </Field>
    );
}
