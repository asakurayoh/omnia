import { DateField } from '@/components/dates/date-field';
import { EntityCombobox } from '@/components/items/entity-combobox';
import { ItemCombobox } from '@/components/items/item-combobox';
import { Input } from '@/components/ui/input';
import { SegmentedControl, SegmentedControlItem } from '@/components/ui/segmented-control';
import { Textarea } from '@/components/ui/textarea';
import { useTranslation } from '@/lib/i18n';
import type { Property, PropertyKind } from '@/types';

type Choice = 'unset' | 'yes' | 'no';

type Props = {
    property: Pick<Property, 'required' | 'entity_type_id' | 'rules'> & {
        /** Those of a property that links to items, which a value associated with an entity never does. */
        links?: Pick<Property, 'id' | 'linked_item_types'>;
        kind: Exclude<PropertyKind, 'url' | 'gallery'>;
    };
    id: string;
    /** Tells a number input apart in its form: see `draftErrors`. */
    name: string;
    /** What it's called, when no label is linked to it: by `id` or, for a yes/no, `<id>-label`. */
    label?: string;
    value: string | null;
    onChange: (value: string | null) => void;
    /** Called on every edit, even one that leaves the value as it was. */
    onEdit: () => void;
    invalid: boolean;
    /** Whether it needs a value for now, when that isn't only up to the property: a yes/no then stays “Not set”. */
    required?: boolean;
    /** The id of a message about it elsewhere in the form. */
    describedBy?: string;
    /** The side that the popover of a date lines up with. */
    align?: 'start' | 'end';
};

/**
 * The field of a single value, by its kind: that of a property, or that a property associates with an entity. A web
 * address has two, and a gallery its own: see `AddressField` and `GalleryField`.
 */
export function PropertyControl({
    property,
    id,
    name,
    label,
    value,
    onChange,
    onEdit,
    invalid,
    required = property.required,
    describedBy,
    align,
}: Props) {
    const t = useTranslation();
    const field = {
        id,
        'aria-label': label,
        'aria-required': required,
        'aria-invalid': invalid,
        'aria-describedby': describedBy,
    };

    switch (property.kind) {
        case 'entity':
            return (
                <EntityCombobox
                    entityType={property.entity_type_id}
                    id={id}
                    label={label}
                    value={value}
                    onChange={onChange}
                    required={required}
                    invalid={invalid}
                    describedBy={describedBy}
                />
            );
        case 'item':
            return (
                property.links && (
                    <ItemCombobox
                        property={property.links}
                        id={id}
                        label={label}
                        value={value}
                        onChange={onChange}
                        required={required}
                        invalid={invalid}
                        describedBy={describedBy}
                    />
                )
            );
        case 'date':
            return (
                <DateField
                    id={id}
                    label={label}
                    value={value ?? ''}
                    onChange={onChange}
                    precision={property.rules?.precision}
                    required={required}
                    invalid={invalid}
                    describedBy={describedBy}
                    align={align}
                />
            );
        case 'long_text':
            return (
                <Textarea
                    {...field}
                    value={value ?? ''}
                    onChange={(event) => onChange(event.target.value)}
                    className="min-h-24"
                />
            );
        case 'number':
            return (
                <Input
                    {...field}
                    name={name}
                    type="number"
                    step="1"
                    min={property.rules?.min ?? undefined}
                    max={property.rules?.max ?? undefined}
                    value={value ?? ''}
                    onChange={(event) => onChange(event.target.value)}
                    // Text a number input can't read stays empty as it grows, so editing it changes no value.
                    onInput={onEdit}
                />
            );
        case 'boolean': {
            // A required yes/no has no “Not set” and starts with nothing chosen.
            const choices: { choice: Choice; label: string }[] = [
                ...(property.required ? [] : [{ choice: 'unset' as const, label: t('items.not_set') }]),
                { choice: 'yes', label: t('common.yes') },
                { choice: 'no', label: t('common.no') },
            ];

            return (
                <div id={id}>
                    <SegmentedControl<Choice>
                        value={(value as Choice | null) ?? (property.required ? null : 'unset')}
                        onValueChange={(choice) => choice && onChange(choice === 'unset' ? null : choice)}
                        aria-label={label}
                        aria-labelledby={label ? undefined : `${id}-label`}
                        aria-required={required}
                        aria-invalid={invalid}
                        aria-describedby={describedBy}
                    >
                        {choices.map(({ choice, label }) => (
                            <SegmentedControlItem key={choice} value={choice}>
                                {label}
                            </SegmentedControlItem>
                        ))}
                    </SegmentedControl>
                </div>
            );
        }
        case 'text':
            return (
                <Input
                    {...field}
                    value={value ?? ''}
                    onChange={(event) => onChange(event.target.value)}
                    // Not for an ISBN: its last character may be an X, which a numeric keypad lacks.
                    inputMode={property.rules?.format === 'barcode' ? 'numeric' : undefined}
                    autoComplete="off"
                />
            );
        default: {
            // A new property kind states its field here.
            const unknown: never = property.kind;
            throw new Error(`No field for the property kind ${String(unknown)}`);
        }
    }
}
