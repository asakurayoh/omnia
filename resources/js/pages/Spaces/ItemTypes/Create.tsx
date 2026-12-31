import type { ReactElement } from 'react';

import { ItemTypeForm, type ItemTypeFormProps } from '@/components/item-type-form';
import { PageHeader } from '@/components/page-header';
import { useTranslate } from '@/i18n';
import { SpaceLayout } from '@/layouts/space-layout';

type Props = Omit<ItemTypeFormProps, 'itemType' | 'action'>;

export default function Create(props: Props) {
    const t = useTranslate();

    return (
        <div className="flex max-w-lg flex-col gap-6">
            <PageHeader title={t('Create an item type')} />
            <ItemTypeForm {...props} action={props.list} />
        </div>
    );
}

Create.layout = (page: ReactElement) => <SpaceLayout>{page}</SpaceLayout>;
