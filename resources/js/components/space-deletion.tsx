import { Form } from '@inertiajs/react';

import { Button } from '@/components/ui/button';
import { Dialog, DialogClose, DialogContent, DialogFooter, DialogTrigger } from '@/components/ui/dialog';
import { Field } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { useTranslate } from '@/i18n';

export function DeleteSpace({ name, deletion }: { name: string; deletion: string }) {
    const t = useTranslate();
    const effect = t(
        'Nobody will be able to open it. You can restore it for 30 days. After that, its data and its files are erased for good.',
    );

    return (
        <>
            <h2 className="text-lg font-semibold">{t('Delete the space')}</h2>
            <p className="text-muted-foreground">{effect}</p>
            <Dialog>
                <DialogTrigger asChild>
                    <Button variant="outline">{t('Delete the space')}</Button>
                </DialogTrigger>
                <DialogContent title={t('Delete this space?')} description={effect}>
                    <Form action={deletion} method="post">
                        {({ errors, processing }) => (
                            <div className="flex flex-col gap-4">
                                <Field
                                    label={t('To confirm, type the name of the space: :name', { name })}
                                    error={errors.name}
                                >
                                    {(control) => (
                                        <Input
                                            {...control}
                                            name="name"
                                            autoComplete="off"
                                            autoCapitalize="none"
                                            spellCheck={false}
                                        />
                                    )}
                                </Field>
                                <DialogFooter>
                                    <DialogClose asChild>
                                        <Button variant="outline">{t('Cancel')}</Button>
                                    </DialogClose>
                                    <Button type="submit" variant="destructive" disabled={processing}>
                                        {t('Delete the space')}
                                    </Button>
                                </DialogFooter>
                            </div>
                        )}
                    </Form>
                </DialogContent>
            </Dialog>
        </>
    );
}

interface RestoreProps {
    eraseOn: string;
    canRestore: boolean;
    deletion: string;
}

/** The only thing left to do with a space being deleted. */
export function RestoreSpace({ eraseOn, canRestore, deletion }: RestoreProps) {
    const t = useTranslate();

    if (!canRestore) {
        return <p>{t('It is too late to restore this space: its data is about to be erased.')}</p>;
    }

    return (
        <div className="flex flex-col items-start gap-3">
            <p>
                {t(
                    'This space is being deleted. Its data will be erased on :date. Until then, you can restore it as it was, with its members.',
                    { date: eraseOn },
                )}
            </p>
            <Form action={deletion} method="delete">
                {({ processing }) => (
                    <Button type="submit" disabled={processing}>
                        {t('Restore the space')}
                    </Button>
                )}
            </Form>
        </div>
    );
}
