import { Form } from '@inertiajs/react';
import { useState } from 'react';

import { DialogButtons } from '@/components/dialog-buttons';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogTrigger } from '@/components/ui/dialog';
import { useTranslate } from '@/i18n';
import { focusContent } from '@/lib/focus';

interface Props {
    name: string;
    /** What the deletion takes away. */
    description: string;
    action: string;
}

/** The button that deletes a row of a list, after a confirmation. */
export function DeleteDialog({ name, description, action }: Props) {
    const t = useTranslate();
    const [open, setOpen] = useState(false);

    return (
        <Dialog open={open} onOpenChange={setOpen}>
            <DialogTrigger asChild>
                <Button variant="outline" aria-label={t('Delete :name', { name })}>
                    {t('Delete')}
                </Button>
            </DialogTrigger>
            <DialogContent title={t('Delete :name?', { name })} description={description}>
                <Form
                    action={action}
                    method="delete"
                    onSuccess={() => {
                        setOpen(false);
                        focusContent();
                    }}
                >
                    {({ processing }) => (
                        <DialogButtons>
                            <Button type="submit" variant="destructive" disabled={processing}>
                                {t('Delete')}
                            </Button>
                        </DialogButtons>
                    )}
                </Form>
            </DialogContent>
        </Dialog>
    );
}
