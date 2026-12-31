import { Field } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useTranslate } from '@/i18n';

interface Props {
    address: string;
    onChange: (address: string) => void;
    /** What the address is for, or `null` for one that people already use: changing it breaks links. */
    purpose: string | null;
    error?: string;
}

/** The field `address` of a form. `useSuggestedAddress` gives its value. */
export function AddressField({ address, onChange, purpose, error }: Props) {
    const t = useTranslate();

    return (
        <Field
            label={t('Address')}
            help={purpose ?? t('If you change it, links to the old address will stop working.')}
            error={error}
        >
            {(control) => (
                <Input
                    {...control}
                    name="address"
                    autoComplete="off"
                    autoCapitalize="none"
                    spellCheck={false}
                    value={address}
                    onChange={({ target }) => onChange(target.value)}
                />
            )}
        </Field>
    );
}
