import type { ReactElement } from 'react';

import { ConfirmDialog } from '@/components/confirm-dialog';
import { FieldForm, type FieldFormProps } from '@/components/field-form';
import { PageHeader } from '@/components/page-header';
import { useTranslate } from '@/i18n';
import { SpaceLayout } from '@/layouts/space-layout';

interface Props extends Required<Omit<FieldFormProps, 'inType'>> {
    /** The name of the type. */
    itemType: string;
    /** Where to share the field, or `null` once it is shared. */
    sharing: string | null;
}

export default function Edit({ itemType, sharing, ...props }: Props) {
    const t = useTranslate();
    const { name } = props.field;

    return (
        <div className="flex max-w-lg flex-col gap-6">
            <PageHeader eyebrow={`${itemType} · ${name}`} title={t('Change a field')} />
            <FieldForm {...props} />
            {sharing && (
                <section className="flex flex-col items-start gap-3 border-t pt-6">
                    <h2 className="text-lg font-semibold">{t('Share this field')}</h2>
                    <p className="text-sm text-muted-foreground">
                        {t(
                            'The other item types can then use it too. If you changed something above, save it first: sharing leaves this page.',
                        )}
                    </p>
                    <ConfirmDialog
                        button={t('Share')}
                        title={t('Share :name?', { name })}
                        description={t(
                            'The other item types will be able to use this field. It keeps its place and its values here. A shared field stays shared: this cannot be undone.',
                        )}
                        action={sharing}
                        method="post"
                    />
                </section>
            )}
        </div>
    );
}

Edit.layout = (page: ReactElement) => <SpaceLayout>{page}</SpaceLayout>;
