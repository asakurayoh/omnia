import type { ReactElement } from 'react';

import { PageHeader } from '@/components/page-header';
import { useTranslate } from '@/i18n';
import { SpaceLayout } from '@/layouts/space-layout';

interface Props {
    space: {
        name: string;
    };
}

export default function Show({ space }: Props) {
    const t = useTranslate();

    return (
        <div className="flex flex-col gap-4">
            <PageHeader title={space.name} />
            <p className="text-muted-foreground">{t('There is nothing here yet.')}</p>
        </div>
    );
}

Show.layout = (page: ReactElement) => <SpaceLayout>{page}</SpaceLayout>;
