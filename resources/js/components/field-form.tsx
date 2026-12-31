import { Form, Link } from '@inertiajs/react';
import { useState } from 'react';

import { AddressField } from '@/components/address-field';
import { Choice } from '@/components/choice';
import { NamedTypes, type UsedBy } from '@/components/field-cells';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Field } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Textarea } from '@/components/ui/textarea';
import { useSuggestedAddress } from '@/hooks/use-suggested-address';
import { useTranslate } from '@/i18n';

export interface FieldKind {
    value: 'text' | 'long_text' | 'number' | 'year' | 'date' | 'duration' | 'link' | 'yes_no';
    title: string;
    help: string;
    /** The most characters of a value, for a kind that limits them. */
    longest: number | null;
}

interface Settings {
    maxLength: number | null;
    format: 'isbn' | 'barcode' | 'email' | null;
    decimals: number | null;
    /** As people write it in the language of the space. */
    minimum: string | null;
    maximum: string | null;
    several: boolean | null;
}

export interface TypeField extends Settings {
    name: string;
    address: string;
    help: string | null;
    /** Only for the field of a type. */
    required?: boolean;
}

export interface FieldFormProps {
    /** The field to change, or nothing for a new one. */
    field?: TypeField;
    /** The types that use a shared field, or nothing for a field that belongs to a type. */
    sharedBy?: readonly UsedBy[] | null;
    /** Whether the form opens from a type, which chooses whether the field is required. */
    inType?: boolean;
    /** The kinds to choose from. A field that exists has only its own. */
    kinds: readonly FieldKind[];
    action: string;
    /** The address of the list, to go back. */
    list: string;
}

/** The names of the settings in the form. */
const SETTINGS = ['max_length', 'format', 'decimals', 'minimum', 'maximum', 'several'];

type Errors = Partial<Record<string, string>>;

export function FieldForm({ field, sharedBy, inType = true, kinds, action, list }: FieldFormProps) {
    const t = useTranslate();
    const { address, followName, changeAddress } = useSuggestedAddress(field?.address);
    const [chosen, setChosen] = useState(field && kinds[0].value);
    const kind = kinds.find(({ value }) => value === chosen);

    return (
        <Form action={action} method={field ? 'put' : 'post'}>
            {({ errors, processing, clearErrors }) => (
                <div className="flex flex-col gap-5">
                    {sharedBy && <SharedBy types={sharedBy} inType={inType} error={errors.types} />}
                    <Field label={t('Name')} error={errors.name}>
                        {(control) => (
                            <Input
                                {...control}
                                name="name"
                                autoComplete="off"
                                defaultValue={field?.name}
                                onChange={({ target }) => followName(target.value)}
                            />
                        )}
                    </Field>
                    <AddressField
                        address={address}
                        onChange={changeAddress}
                        purpose={field ? null : t('It will be part of the links that filter the items by this field.')}
                        error={errors.address}
                    />
                    {field ? (
                        <div className="flex flex-col gap-1.5 text-sm">
                            <p className="font-semibold">{t('Kind')}</p>
                            <p>{kind?.title}</p>
                            <p className="text-muted-foreground">{t('The kind of a field never changes.')}</p>
                        </div>
                    ) : (
                        <Choice
                            name="kind"
                            label={t('Kind')}
                            options={kinds.map(({ value, title, help }) => ({ value, label: title, help }))}
                            error={errors.kind}
                            onChange={(value) => {
                                setChosen(value);
                                clearErrors('kind', ...SETTINGS);
                            }}
                        />
                    )}
                    {/* The key empties the settings that two kinds share. */}
                    {kind && <KindSettings key={kind.value} kind={kind} settings={field} errors={errors} />}
                    <Field
                        label={t('Help text')}
                        help={t('It is shown under the field, to explain what to fill in. You can leave it empty.')}
                        error={errors.help}
                    >
                        {(control) => <Textarea {...control} name="help" defaultValue={field?.help ?? undefined} />}
                    </Field>
                    {inType && kind?.value !== 'yes_no' && (
                        <Checkbox
                            name="required"
                            value="1"
                            label={t('Required')}
                            help={t("An item can't be saved while this field is empty.")}
                            defaultChecked={field?.required}
                        />
                    )}
                    {field && (
                        <p className="text-sm text-muted-foreground">
                            {t('These choices change no existing item: each one is checked the next time it is saved.')}
                        </p>
                    )}
                    <div className="flex flex-wrap gap-2 *:max-w-full">
                        <Button type="submit" disabled={processing}>
                            {field ? t('Save') : inType ? t('Add the field') : t('Create the field')}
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

/** Which types a change reaches. */
function SharedBy({ types, inType, error }: { types: readonly UsedBy[]; inType: boolean; error?: string }) {
    const t = useTranslate();

    return (
        <div className="flex flex-col gap-1.5 rounded-md border bg-card p-4 text-sm wrap-anywhere">
            {types.length > 0 ? (
                <>
                    <p>{t('This field is shared. Your changes apply to every item type that uses it:')}</p>
                    <ul className="list-disc pl-5 font-semibold">
                        {types.map(({ id, name }) => (
                            <li key={id}>{name}</li>
                        ))}
                    </ul>
                </>
            ) : (
                <p>{t('No item type uses this field.')}</p>
            )}
            {inType && <p>{t('Only its place and “Required” are specific to each item type.')}</p>}
            {error && (
                <p role="alert" className="text-destructive">
                    {error}
                </p>
            )}
            <NamedTypes types={types} />
        </div>
    );
}

interface KindSettingsProps {
    kind: FieldKind;
    settings?: Settings;
    errors: Errors;
}

/** Only the settings that the kind has. */
function KindSettings({ kind: { value: kind, longest }, settings, errors }: KindSettingsProps) {
    const t = useTranslate();

    return (
        <>
            {longest !== null && (
                <Field
                    label={t('Maximum length')}
                    help={t('In characters. Leave it empty for the most possible, :count.', { count: longest })}
                    error={errors.max_length}
                >
                    {(control) => (
                        <Input
                            {...control}
                            name="max_length"
                            inputMode="numeric"
                            autoComplete="off"
                            defaultValue={settings?.maxLength ?? undefined}
                        />
                    )}
                </Field>
            )}
            {kind === 'text' && (
                <Choice
                    name="format"
                    label={t('Format')}
                    options={[
                        { value: '', label: t('None') },
                        { value: 'isbn', label: t('ISBN') },
                        { value: 'barcode', label: t('Barcode') },
                        { value: 'email', label: t('Email') },
                    ]}
                    selected={settings?.format ?? ''}
                    error={errors.format}
                />
            )}
            {kind === 'number' && (
                <>
                    <Choice
                        name="decimals"
                        label={t('Decimals')}
                        options={['0', '1', '2', '3', '4'].map((count) => ({ value: count, label: count }))}
                        selected={String(settings?.decimals ?? 0)}
                        error={errors.decimals}
                    />
                    {/* The keyboard for numbers of an iPhone has no minus sign, so these keep the ordinary one. */}
                    <Field
                        label={t('Minimum')}
                        help={t('This number is allowed too. You can leave it empty.')}
                        error={errors.minimum}
                    >
                        {(control) => (
                            <Input
                                {...control}
                                name="minimum"
                                autoComplete="off"
                                defaultValue={settings?.minimum ?? undefined}
                            />
                        )}
                    </Field>
                    <Field
                        label={t('Maximum')}
                        help={t('This number is allowed too. You can leave it empty.')}
                        error={errors.maximum}
                    >
                        {(control) => (
                            <Input
                                {...control}
                                name="maximum"
                                autoComplete="off"
                                defaultValue={settings?.maximum ?? undefined}
                            />
                        )}
                    </Field>
                </>
            )}
            {kind === 'link' && (
                <Checkbox
                    name="several"
                    value="1"
                    label={t('Several values')}
                    help={t('An item can have more than one link in this field.')}
                    defaultChecked={settings?.several ?? false}
                />
            )}
        </>
    );
}
