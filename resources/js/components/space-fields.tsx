import { useState } from 'react';

import { LanguageChoice } from '@/components/language-choice';
import { Field } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { type Locale, useTranslate } from '@/i18n';
import { suggestAddress } from '@/lib/space-address';

interface Props {
    space?: { name: string; address: string; language: Locale };
    errors: Partial<Record<string, string>>;
}

/** The name, address and language of a space. The address of a new one follows its name, until someone changes it. */
export function SpaceFields({ space, errors }: Props) {
    const t = useTranslate();
    const [address, setAddress] = useState(space?.address ?? '');
    const [isSuggested, setIsSuggested] = useState(!space);

    return (
        <>
            <Field label={t('Name')} error={errors.name}>
                {(control) => (
                    <Input
                        {...control}
                        name="name"
                        autoComplete="off"
                        defaultValue={space?.name}
                        onChange={({ target }) => isSuggested && setAddress(suggestAddress(target.value))}
                    />
                )}
            </Field>
            <Field
                label={t('Address')}
                help={
                    space
                        ? t('If you change it, links to the old address will stop working.')
                        : t('People open the space at this address, after the address of the site and a slash.')
                }
                error={errors.address}
            >
                {(control) => (
                    <Input
                        {...control}
                        name="address"
                        autoComplete="off"
                        autoCapitalize="none"
                        spellCheck={false}
                        value={address}
                        onChange={({ target }) => {
                            setAddress(target.value);
                            setIsSuggested(!space && target.value === '');
                        }}
                    />
                )}
            </Field>
            <LanguageChoice label={t('Language of the space')} selected={space?.language} error={errors.language} />
        </>
    );
}
