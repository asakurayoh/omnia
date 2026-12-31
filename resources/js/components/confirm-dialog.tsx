import { Form } from '@inertiajs/react';
import { type ComponentProps, useState } from 'react';

import { DialogButtons } from '@/components/dialog-buttons';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogTrigger } from '@/components/ui/dialog';
import { focusContent } from '@/lib/focus';

interface Props {
    /** The text of both buttons: the one that opens the dialog, and the one that confirms. */
    button: string;
    /** What the first button does, for screen readers, when it is in a row: it names the row. */
    label?: string;
    title: string;
    /** What the action changes. */
    description: string;
    action: string;
    method: 'post' | 'delete';
    variant?: ComponentProps<typeof Button>['variant'];
}

/** A button that sends something, after a confirmation. */
export function ConfirmDialog({ button, label, title, description, action, method, variant }: Props) {
    const [open, setOpen] = useState(false);

    return (
        <Dialog open={open} onOpenChange={setOpen}>
            <DialogTrigger asChild>
                <Button variant="outline" aria-label={label}>
                    {button}
                </Button>
            </DialogTrigger>
            <DialogContent title={title} description={description}>
                <Form
                    action={action}
                    method={method}
                    onSuccess={() => {
                        setOpen(false);
                        focusContent();
                    }}
                >
                    {({ processing }) => (
                        <DialogButtons>
                            <Button type="submit" variant={variant} disabled={processing}>
                                {button}
                            </Button>
                        </DialogButtons>
                    )}
                </Form>
            </DialogContent>
        </Dialog>
    );
}
