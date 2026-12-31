import type { ReactElement } from 'react';

import { FieldForm, type FieldFormProps } from '@/components/field-form';
import { PageHeader } from '@/components/page-header';
import { useTranslate } from '@/i18n';
import { SpaceLayout } from '@/layouts/space-layout';

interface Props extends Omit<FieldFormProps, 'field' | 'action'> {
    /** The name of the type. */
    itemType: string;
}

export default function Create({ itemType, ...props }: Props) {
    const t = useTranslate();

    return (
        <div className="flex max-w-lg flex-col gap-6">
            <PageHeader eyebrow={itemType} title={t('Add a field')} />
            <FieldForm {...props} action={props.list} />
        </div>
    );
}

Create.layout = (page: ReactElement) => <SpaceLayout>{page}</SpaceLayout>;
