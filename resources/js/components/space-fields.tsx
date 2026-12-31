import { AddressField } from '@/components/address-field';
import { LanguageChoice } from '@/components/language-choice';
import { Field } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useSuggestedAddress } from '@/hooks/use-suggested-address';
import { type Locale, useTranslate } from '@/i18n';

interface Props {
    space?: { name: string; address: string; language: Locale };
    errors: Partial<Record<string, string>>;
}

/** The name, address and language of a space. The address of a new one follows its name, until someone changes it. */
export function SpaceFields({ space, errors }: Props) {
    const t = useTranslate();
    const { address, followName, changeAddress } = useSuggestedAddress(space?.address);

    return (
        <>
            <Field label={t('Name')} error={errors.name}>
                {(control) => (
                    <Input
                        {...control}
                        name="name"
                        autoComplete="off"
                        defaultValue={space?.name}
                        onChange={({ target }) => followName(target.value)}
                    />
                )}
            </Field>
            <AddressField
                address={address}
                onChange={changeAddress}
                purpose={
                    space
                        ? null
                        : t('People open the space at this address, after the address of the site and a slash.')
                }
                error={errors.address}
            />
            <LanguageChoice label={t('Language of the space')} selected={space?.language} error={errors.language} />
        </>
    );
}
