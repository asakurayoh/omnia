import { Link } from '@inertiajs/react';
import { PlusIcon } from 'lucide-react';
import type { ReactElement } from 'react';

import { DeleteDialog } from '@/components/delete-dialog';
import {
    FieldKindCell,
    fieldLabel,
    FieldName,
    type ListedField,
    NamedTypes,
    typeNames,
    type UsedBy,
} from '@/components/field-cells';
import { PageHeader } from '@/components/page-header';
import { Button } from '@/components/ui/button';
import { Actions, Table } from '@/components/ui/table';
import { useTranslate } from '@/i18n';
import { SpaceLayout } from '@/layouts/space-layout';

interface SharedField extends ListedField {
    types: UsedBy[];
    link: string;
}

interface Props {
    fields: SharedField[];
    /** The address of the form for a new one. */
    create: string;
}

export default function Index({ fields, create }: Props) {
    const t = useTranslate();
    const button = (
        <Button asChild>
            <Link href={create}>
                <PlusIcon aria-hidden="true" />
                {t('Create a shared field')}
            </Link>
        </Button>
    );
    const explanation = (
        <p className="max-w-prose text-muted-foreground">
            {t(
                'A shared field means the same thing in several item types, like “Location”. You change it once, for all of them.',
            )}
        </p>
    );

    if (fields.length === 0) {
        return (
            <div className="flex flex-col items-start gap-4">
                <PageHeader title={t('Shared fields')} />
                {explanation}
                {button}
            </div>
        );
    }

    return (
        <div className="flex flex-col gap-6">
            <PageHeader title={t('Shared fields')} count={fields.length} action={button} />
            {explanation}
            <Table
                label={t('Shared fields')}
                columns={[t('Name'), t('Kind'), t('Item types'), t('Actions')]}
                rows={fields.map((field) => {
                    const name = fieldLabel(field, fields);

                    return {
                        key: field.id,
                        cells: [
                            <FieldName field={field} />,
                            <FieldKindCell field={field} />,
                            field.types.length > 0 ? typeNames(field.types) : t('None'),
                            <Actions>
                                <Button asChild variant="outline">
                                    <Link href={field.link} aria-label={t('Change :name', { name })}>
                                        {t('Change')}
                                    </Link>
                                </Button>
                                <DeleteDialog
                                    name={name}
                                    description={
                                        field.types.length > 0
                                            ? t('These item types lose this field: :types. This cannot be undone.', {
                                                  types: typeNames(field.types),
                                              })
                                            : t('No item type uses this field. This cannot be undone.')
                                    }
                                    action={field.link}
                                >
                                    <NamedTypes types={field.types} />
                                </DeleteDialog>
                            </Actions>,
                        ],
                    };
                })}
            />
        </div>
    );
}

Index.layout = (page: ReactElement) => <SpaceLayout>{page}</SpaceLayout>;
