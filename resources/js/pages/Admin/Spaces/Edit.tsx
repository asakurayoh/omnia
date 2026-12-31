import { Form, Link } from '@inertiajs/react';
import type { ReactElement } from 'react';

import { PageHeader } from '@/components/page-header';
import { DeleteSpace, RestoreSpace } from '@/components/space-deletion';
import { SpaceFields } from '@/components/space-fields';
import { Button } from '@/components/ui/button';
import { Dialog, DialogClose, DialogContent, DialogFooter, DialogTrigger } from '@/components/ui/dialog';
import { useAddresses } from '@/hooks/use-addresses';
import { type Locale, useTranslate } from '@/i18n';
import { MainLayout } from '@/layouts/main-layout';

interface Props {
    space: {
        name: string;
        address: string;
        language: Locale;
        state: 'open' | 'closed';
        /** The day its data will be erased, when it is being deleted. */
        eraseOn: string | null;
        canRestore: boolean;
        links: { edit: string; closure: string; deletion: string };
    };
}

export default function Edit({ space }: Props) {
    const t = useTranslate();
    const { adminSpaces } = useAddresses();
    const header = <PageHeader eyebrow={space.name} title={t('Change a space')} />;

    if (space.eraseOn) {
        return (
            <div className="flex max-w-lg flex-col gap-8">
                {header}
                <RestoreSpace eraseOn={space.eraseOn} canRestore={space.canRestore} deletion={space.links.deletion} />
            </div>
        );
    }

    return (
        <div className="flex max-w-lg flex-col gap-8">
            {header}
            <Form action={space.links.edit} method="put">
                {({ errors, processing }) => (
                    <div className="flex flex-col gap-5">
                        <SpaceFields space={space} errors={errors} />
                        <div className="flex flex-wrap gap-2">
                            <Button type="submit" disabled={processing}>
                                {t('Save')}
                            </Button>
                            <Button asChild variant="outline">
                                <Link href={adminSpaces}>{t('Cancel')}</Link>
                            </Button>
                        </div>
                    </div>
                )}
            </Form>
            <section className="flex flex-col items-start gap-3 border-t pt-6">
                {space.state === 'open' ? (
                    <Close closure={space.links.closure} />
                ) : (
                    <Reopen closure={space.links.closure} />
                )}
            </section>
            <section className="flex flex-col items-start gap-3 border-t pt-6">
                <DeleteSpace name={space.name} deletion={space.links.deletion} />
            </section>
        </div>
    );
}

Edit.layout = (page: ReactElement) => <MainLayout>{page}</MainLayout>;

function Close({ closure }: { closure: string }) {
    const t = useTranslate();
    const effect = t('Its members will only see that it is closed. It keeps its data, and you can reopen it.');

    return (
        <>
            <h2 className="text-lg font-semibold">{t('Close the space')}</h2>
            <p className="text-muted-foreground">{effect}</p>
            <Dialog>
                <DialogTrigger asChild>
                    <Button variant="outline">{t('Close the space')}</Button>
                </DialogTrigger>
                <DialogContent title={t('Close this space?')} description={effect}>
                    <Form action={closure} method="post">
                        {({ processing }) => (
                            <DialogFooter>
                                <DialogClose asChild>
                                    <Button variant="outline">{t('Cancel')}</Button>
                                </DialogClose>
                                <Button type="submit" variant="destructive" disabled={processing}>
                                    {t('Close the space')}
                                </Button>
                            </DialogFooter>
                        )}
                    </Form>
                </DialogContent>
            </Dialog>
        </>
    );
}

function Reopen({ closure }: { closure: string }) {
    const t = useTranslate();

    return (
        <>
            <h2 className="text-lg font-semibold">{t('Reopen the space')}</h2>
            <p className="text-muted-foreground">{t('Its members will find everything as they left it.')}</p>
            <Form action={closure} method="delete">
                {({ processing }) => (
                    <Button type="submit" variant="outline" disabled={processing}>
                        {t('Reopen the space')}
                    </Button>
                )}
            </Form>
        </>
    );
}
