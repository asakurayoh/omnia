import type { ComponentProps } from 'react';

import { Field, FieldError, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useTranslation } from '@/lib/i18n';
import type { AddressDraft } from '@/lib/item-values';
import { cn } from '@/lib/utils';
import { domainOf, typedUrl } from '@/lib/web-address';

/** The two fields of a web address: the address, and the text to show in its place, side by side when there is room. */
export function AddressField({
    id,
    required,
    value,
    onChange,
    errors,
    invalid = false,
    describedBy,
}: {
    /** The id of the address; the label of the property has the id `<id>-label`. */
    id: string;
    /** Whether the address is, which the label of the property shows. */
    required: boolean;
    value: AddressDraft;
    onChange: (value: AddressDraft) => void;
    /** Already translated. */
    errors: Partial<Record<keyof AddressDraft, string>>;
    /** Whether the address is wrong for a reason that shows elsewhere in the form, in the message `describedBy`. */
    invalid?: boolean;
    describedBy?: string;
}) {
    const t = useTranslation();
    const url = typedUrl(value.url);

    const isInvalid = (name: keyof AddressDraft) => !!errors[name] || (name === 'url' && invalid);

    const part = (name: keyof AddressDraft, partId: string, label: string, props: ComponentProps<typeof Input>) => (
        <Field data-invalid={isInvalid(name)} className="gap-1">
            <FieldLabel
                id={`${partId}-part`}
                htmlFor={partId}
                className={cn('text-xs font-normal', isInvalid(name) ? 'text-destructive' : 'text-muted-foreground')}
            >
                {label}
            </FieldLabel>
            <Input
                id={partId}
                aria-labelledby={`${id}-label ${partId}-part`}
                aria-invalid={isInvalid(name)}
                autoComplete="off"
                value={value[name]}
                onChange={(event) => onChange({ ...value, [name]: event.target.value })}
                {...props}
            />
            <FieldError>{errors[name]}</FieldError>
        </Field>
    );

    return (
        <div className="@container/address min-w-0">
            <div className="grid gap-x-3 gap-y-2.5 @sm/address:grid-cols-2">
                {part('url', id, t('items.address'), {
                    'aria-required': required,
                    'aria-describedby': describedBy,
                    inputMode: 'url',
                    autoCapitalize: 'none',
                    spellCheck: false,
                })}
                {part('text', `${id}-text`, t('items.address_text'), {
                    placeholder: url ? domainOf(url) : undefined,
                })}
            </div>
        </div>
    );
}
