import type { ReactElement } from 'react';

import { ItemTypeForm, type ItemTypeFormProps } from '@/components/item-type-form';
import { PageHeader } from '@/components/page-header';
import { useTranslate } from '@/i18n';
import { SpaceLayout } from '@/layouts/space-layout';

type Props = Required<ItemTypeFormProps>;

export default function Edit(props: Props) {
    const t = useTranslate();

    return (
        <div className="flex max-w-lg flex-col gap-6">
            <PageHeader eyebrow={props.itemType.pluralName} title={t('Change an item type')} />
            <ItemTypeForm {...props} />
        </div>
    );
}

Edit.layout = (page: ReactElement) => <SpaceLayout>{page}</SpaceLayout>;
