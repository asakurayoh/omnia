import {
    AlertDialog,
    AlertDialogClose,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import { useRetained } from '@/hooks/use-retained';
import { useTranslation } from '@/lib/i18n';
import { lowercaseName, nameForm } from '@/lib/text';
import { bodyContainer, lightBackdrop } from '@/lib/utils';
import type { TypeName } from '@/types';

/**
 * Asks whether to save an entity whose title another one of its type already has, over the form, which Cancel goes back
 * to. `existing` is the title of the other one; the dialog is open while there is one.
 */
export function DuplicateDialog({
    existing,
    type,
    editing,
    disabled,
    onClose,
    onAccept,
}: {
    existing: string | undefined;
    type: Pick<TypeName, 'singular' | 'gender'>;
    /** Whether the form edits an entity rather than adds one. */
    editing: boolean;
    /** Whether it can't be saved yet: the form still reads its image. */
    disabled: boolean;
    onClose: () => void;
    onAccept: () => void;
}) {
    const t = useTranslation();
    const shown = useRetained(existing);
    const name = lowercaseName(type.singular.trim());
    const exists = t(`entities.duplicate_exists_${nameForm(name, type.gender, t.locale)}`, { name });

    return (
        // Rendered at the end of the body, out of the form it opens over.
        <AlertDialog
            open={!!existing}
            onOpenChange={(open, details) => {
                if (open) return;
                onClose();
                if (details.returnValue === 'accept') onAccept();
            }}
            container={bodyContainer()}
        >
            {shown && (
                <AlertDialogContent backdropClassName={lightBackdrop}>
                    <AlertDialogHeader>
                        <AlertDialogTitle className="break-words">
                            {t('entities.duplicate_title', { name: shown })}
                        </AlertDialogTitle>
                        <AlertDialogDescription>
                            {exists} {t(editing ? 'entities.duplicate_save' : 'entities.duplicate_add')}
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogClose render={<Button type="button" variant="outline" />}>
                            {t('common.cancel')}
                        </AlertDialogClose>
                        <AlertDialogClose render={<Button type="button" />} value="accept" disabled={disabled}>
                            {t(editing ? 'entities.save_anyway' : 'entities.add_anyway')}
                        </AlertDialogClose>
                    </AlertDialogFooter>
                </AlertDialogContent>
            )}
        </AlertDialog>
    );
}
