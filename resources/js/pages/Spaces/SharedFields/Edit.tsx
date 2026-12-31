import type { ReactElement } from 'react';

import { FieldForm, type FieldFormProps } from '@/components/field-form';
import { PageHeader } from '@/components/page-header';
import { useTranslate } from '@/i18n';
import { SpaceLayout } from '@/layouts/space-layout';

export default function Edit(props: Required<Omit<FieldFormProps, 'inType'>>) {
    const t = useTranslate();

    return (
        <div className="flex max-w-lg flex-col gap-6">
            <PageHeader eyebrow={`${t('Shared fields')} · ${props.field.name}`} title={t('Change a shared field')} />
            <FieldForm {...props} inType={false} />
        </div>
    );
}

Edit.layout = (page: ReactElement) => <SpaceLayout>{page}</SpaceLayout>;
