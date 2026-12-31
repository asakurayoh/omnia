import type { ReactNode } from 'react';

import { ConfirmDialog } from '@/components/confirm-dialog';
import { useTranslate } from '@/i18n';

interface Props {
    name: string;
    /** What the deletion takes away. */
    description: string;
    action: string;
    /** Hidden fields, to send with it. */
    children?: ReactNode;
}

/** The button that deletes a row of a list, after a confirmation. */
export function DeleteDialog({ name, description, action, children }: Props) {
    const t = useTranslate();

    return (
        <ConfirmDialog
            button={t('Delete')}
            label={t('Delete :name', { name })}
            title={t('Delete :name?', { name })}
            description={description}
            action={action}
            method="delete"
            variant="destructive"
        >
            {children}
        </ConfirmDialog>
    );
}
