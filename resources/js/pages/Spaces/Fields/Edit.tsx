import type { ReactElement } from 'react';

import { FieldForm, type FieldFormProps } from '@/components/field-form';
import { PageHeader } from '@/components/page-header';
import { useTranslate } from '@/i18n';
import { SpaceLayout } from '@/layouts/space-layout';

interface Props extends Required<FieldFormProps> {
    /** The name of the type. */
    itemType: string;
}

export default function Edit({ itemType, ...props }: Props) {
    const t = useTranslate();

    return (
        <div className="flex max-w-lg flex-col gap-6">
            <PageHeader eyebrow={`${itemType} · ${props.field.name}`} title={t('Change a field')} />
            <FieldForm {...props} />
        </div>
    );
}

Edit.layout = (page: ReactElement) => <SpaceLayout>{page}</SpaceLayout>;
