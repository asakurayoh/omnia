import type { ReactElement } from 'react';

import { FieldForm, type FieldFormProps } from '@/components/field-form';
import { PageHeader } from '@/components/page-header';
import { useTranslate } from '@/i18n';
import { SpaceLayout } from '@/layouts/space-layout';

export default function Create(props: Pick<FieldFormProps, 'kinds' | 'list'>) {
    const t = useTranslate();

    return (
        <div className="flex max-w-lg flex-col gap-6">
            <PageHeader eyebrow={t('Shared fields')} title={t('Create a shared field')} />
            <FieldForm {...props} action={props.list} inType={false} />
        </div>
    );
}

Create.layout = (page: ReactElement) => <SpaceLayout>{page}</SpaceLayout>;
