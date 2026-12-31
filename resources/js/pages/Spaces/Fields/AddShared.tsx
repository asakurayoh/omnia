import { Form, Link } from '@inertiajs/react';
import { type ReactElement, useState } from 'react';

import { Choice } from '@/components/choice';
import { type ListedField, typeNames, type UsedBy } from '@/components/field-cells';
import { PageHeader } from '@/components/page-header';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { useTranslate } from '@/i18n';
import { SpaceLayout } from '@/layouts/space-layout';

interface SharedField extends ListedField {
    types: UsedBy[];
    canBeRequired: boolean;
}

interface Props {
    /** The name of the type. */
    itemType: string;
    /** The shared fields that the type doesn't have. */
    fields: SharedField[];
    action: string;
    /** The address of the list of the fields of the type, to go back. */
    list: string;
    /** The address of the shared fields of the space. */
    sharedFields: string;
}

export default function AddShared({ itemType, fields, action, list, sharedFields }: Props) {
    const t = useTranslate();
    const [chosen, setChosen] = useState<string>();
    const describe = ({ address, kind, settings, types }: SharedField) =>
        [
            address,
            kind,
            ...settings.map(({ label, value }) => t(':label: :value', { label, value })),
            ...(types.length > 0 ? [t(':label: :value', { label: t('Item types'), value: typeNames(types) })] : []),
        ].join(' · ');

    return (
        <div className="flex max-w-lg flex-col gap-6">
            <PageHeader eyebrow={itemType} title={t('Add a shared field')} />
            {fields.length === 0 ? (
                <>
                    <p className="text-muted-foreground">
                        {t(
                            'There is no other shared field to add. Create one in “Shared fields”, or open a field of another item type to share it.',
                        )}
                    </p>
                    <div className="flex flex-wrap gap-2 *:max-w-full">
                        <Button asChild>
                            <Link href={sharedFields}>{t('Shared fields')}</Link>
                        </Button>
                        <Button asChild variant="outline">
                            <Link href={list}>{t('Cancel')}</Link>
                        </Button>
                    </div>
                </>
            ) : (
                <Form action={action} method="post">
                    {({ errors, processing, clearErrors }) => (
                        <div className="flex flex-col gap-5 wrap-anywhere">
                            <Choice
                                name="field"
                                label={t('Shared field')}
                                options={fields.map((field) => ({
                                    value: field.id,
                                    label: field.name,
                                    help: describe(field),
                                }))}
                                error={errors.field}
                                onChange={(id) => {
                                    setChosen(id);
                                    clearErrors('field');
                                }}
                            />
                            {fields.find(({ id }) => id === chosen)?.canBeRequired !== false && (
                                <Checkbox
                                    name="required"
                                    value="1"
                                    label={t('Required')}
                                    help={t("An item can't be saved while this field is empty.")}
                                />
                            )}
                            <div className="flex flex-wrap gap-2 *:max-w-full">
                                <Button type="submit" disabled={processing}>
                                    {t('Add the field')}
                                </Button>
                                <Button asChild variant="outline">
                                    <Link href={list}>{t('Cancel')}</Link>
                                </Button>
                            </div>
                        </div>
                    )}
                </Form>
            )}
        </div>
    );
}

AddShared.layout = (page: ReactElement) => <SpaceLayout>{page}</SpaceLayout>;
