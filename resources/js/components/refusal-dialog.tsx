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
import { bodyContainer } from '@/lib/utils';

/** What was refused, as the title, and why, as the description. */
export type Refusal = { title: string; description: string };

/** Says why an action was refused, over the dialog it was refused in. Its only button, OK, changes nothing. */
export function RefusalDialog({ refusal, onClose }: { refusal: Refusal | null; onClose: () => void }) {
    const t = useTranslation();
    const shown = useRetained(refusal);

    return (
        // Rendered at the end of the body, out of the form of the dialog it opens over.
        <AlertDialog
            open={!!refusal}
            onOpenChange={(open) => {
                if (!open) onClose();
            }}
            container={bodyContainer()}
        >
            {shown && (
                // A light backdrop without blur, so the dialog below, where the action was refused, stays readable.
                <AlertDialogContent backdropClassName="bg-black/30 backdrop-blur-none">
                    <AlertDialogHeader>
                        <AlertDialogTitle>{shown.title}</AlertDialogTitle>
                        <AlertDialogDescription>{shown.description}</AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogClose render={<Button type="button" />}>{t('common.ok')}</AlertDialogClose>
                    </AlertDialogFooter>
                </AlertDialogContent>
            )}
        </AlertDialog>
    );
}
