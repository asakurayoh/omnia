import { Form, Link } from '@inertiajs/react';

import { AddressField } from '@/components/address-field';
import { Choice } from '@/components/choice';
import { IconChoice, type IconOption } from '@/components/icon-choice';
import { Button } from '@/components/ui/button';
import { Field } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useSuggestedAddress } from '@/hooks/use-suggested-address';
import { useTranslate } from '@/i18n';

export interface ItemType {
    pluralName: string;
    singularName: string;
    address: string;
    /** Missing in a space that was never in French. */
    gender: 'masculine' | 'feminine' | null;
    icon: string;
}

export interface ItemTypeFormProps {
    /** The type to change, or nothing for a new one. */
    itemType?: ItemType;
    icons: readonly IconOption[];
    /** Whether the language of the space gives names a gender. */
    hasGender: boolean;
    action: string;
    /** The address of the list, to go back. */
    list: string;
}

export function ItemTypeForm({ itemType, icons, hasGender, action, list }: ItemTypeFormProps) {
    const t = useTranslate();
    const { address, followName, changeAddress } = useSuggestedAddress(itemType?.address);

    return (
        <Form action={action} method={itemType ? 'put' : 'post'}>
            {({ errors, processing }) => (
                <div className="flex flex-col gap-5">
                    <Field label={t('Plural name')} help={t('For example: Books')} error={errors.plural_name}>
                        {(control) => (
                            <Input
                                {...control}
                                name="plural_name"
                                autoComplete="off"
                                defaultValue={itemType?.pluralName}
                                onChange={({ target }) => followName(target.value)}
                            />
                        )}
                    </Field>
                    <Field label={t('Singular name')} help={t('For example: Book')} error={errors.singular_name}>
                        {(control) => (
                            <Input
                                {...control}
                                name="singular_name"
                                autoComplete="off"
                                defaultValue={itemType?.singularName}
                            />
                        )}
                    </Field>
                    {hasGender && (
                        <Choice
                            name="gender"
                            label={t('Grammatical gender')}
                            options={[
                                { value: 'masculine', label: t('Masculine') },
                                { value: 'feminine', label: t('Feminine') },
                            ]}
                            selected={itemType?.gender ?? undefined}
                            error={errors.gender}
                        />
                    )}
                    <AddressField
                        address={address}
                        onChange={changeAddress}
                        purpose={itemType ? null : t('It will be part of the address of the pages of these items.')}
                        error={errors.address}
                    />
                    <IconChoice icons={icons} selected={itemType?.icon} error={errors.icon} />
                    <div className="flex flex-wrap gap-2 *:max-w-full">
                        <Button type="submit" disabled={processing}>
                            {itemType ? t('Save') : t('Create the item type')}
                        </Button>
                        <Button asChild variant="outline">
                            <Link href={list}>{t('Cancel')}</Link>
                        </Button>
                    </div>
                </div>
            )}
        </Form>
    );
}
